use proc_macro::TokenStream;
use proc_macro2::{Literal, TokenStream as TokenStream2};
use quote::quote;
use syn::{parse_macro_input, Data, DataStruct, DeriveInput, Field, Ident, Type};

/// Returns `"usize"` or `"isize"` when `ty` is written as one of these
/// pointer-sized primitives (`usize`, `core::primitive::usize`,
/// `::std::primitive::isize`, ...).
///
/// The check is syntactic: a type alias of `usize` is not recognized here,
/// but it still fails to compile because `usize` does not implement the
/// traits.
fn pointer_sized_name(ty: &Type) -> Option<&'static str> {
    let path = match ty {
        Type::Group(group) => return pointer_sized_name(&group.elem),
        Type::Paren(paren) => return pointer_sized_name(&paren.elem),
        Type::Path(type_path) if type_path.qself.is_none() => &type_path.path,
        _ => return None,
    };
    if path
        .segments
        .iter()
        .any(|segment| !segment.arguments.is_none())
    {
        return None;
    }
    let names: Vec<String> = path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    let primitive = match names.as_slice() {
        [name] if path.leading_colon.is_none() => name,
        [root, module, name] if (root == "core" || root == "std") && module == "primitive" => name,
        _ => return None,
    };
    match primitive.as_str() {
        "usize" => Some("usize"),
        "isize" => Some("isize"),
        _ => None,
    }
}

/// Returns the struct to expand, or the compile errors of an input that the
/// derive named `derive_name` does not support.
fn supported_struct<'a>(
    input: &'a DeriveInput,
    derive_name: &str,
) -> Result<&'a DataStruct, TokenStream2> {
    let kind = match &input.data {
        Data::Struct(data) => {
            return match reject_pointer_sized_fields(&input.ident, data, derive_name) {
                Some(errors) => Err(errors),
                None => Ok(data),
            };
        }
        Data::Enum(_) => "an enum",
        // The size of a union cannot be computed from its fields here, so it
        // needs a hand-written implementation.
        Data::Union(_) => "a union",
    };
    let name = &input.ident;
    let message = format!(
        "#[derive({derive_name})] supports only structs, and `{name}` is {kind}. Use a struct, \
         or implement `EncodeRaw`, `DecodeRaw` and `SerializedStruct` by hand for this type."
    );
    Err(syn::Error::new_spanned(name, message).to_compile_error())
}

/// Builds one compile error per `usize`/`isize` field of the struct `name`,
/// or `None` when there is none.
///
/// The encoded layout must not depend on the target, and these types are
/// 4 bytes on 32-bit targets (such as `wasm32`) and 8 bytes on 64-bit ones.
fn reject_pointer_sized_fields(
    name: &Ident,
    data: &DataStruct,
    derive_name: &str,
) -> Option<TokenStream2> {
    let errors: Vec<TokenStream2> = data
        .fields
        .iter()
        .enumerate()
        .filter_map(|(index, field)| {
            let primitive = pointer_sized_name(&field.ty)?;
            let field_name = match field.ident {
                Some(ref ident) => ident.to_string(),
                None => index.to_string(),
            };
            let message = format!(
                "#[derive({derive_name})] does not support the `{primitive}` field `{field_name}` \
                 of `{name}`: its size depends on the target platform. Use a fixed-width type \
                 (for example `u64` or `i64`), or implement `EncodeRaw`, `DecodeRaw` and \
                 `SerializedStruct` by hand for this struct."
            );
            Some(syn::Error::new_spanned(&field.ty, message).to_compile_error())
        })
        .collect();
    if errors.is_empty() {
        None
    } else {
        Some(quote! { #(#errors)* })
    }
}

fn derive_encode_field(index: (usize, &Field)) -> TokenStream2 {
    let name = match index.1.ident {
        Some(ref d) => quote! {#d},
        None => {
            let l = Literal::usize_unsuffixed(index.0);
            quote! {#l}
        }
    };

    quote! {
        offset += self.#name.encode(&mut data[offset..]);
    }
}

fn derive_encode_struct_wrap(name: &Ident, internal: impl Into<TokenStream2>) -> TokenStream2 {
    let internal = internal.into();
    quote! {
        impl serialized_struct::EncodeRaw for #name {
            fn encode(&self, data: &mut [u8]) -> usize{
                #internal
            }
        }
    }
}
fn derive_encode_struct_impl(name: &Ident, s: &DataStruct) -> TokenStream2 {
    // We only handle structs with named fields
    let field_inits = match &s.fields {
        syn::Fields::Named(ref f) => f.named.iter().enumerate().map(derive_encode_field),
        syn::Fields::Unnamed(ref f) => f.unnamed.iter().enumerate().map(derive_encode_field),
        syn::Fields::Unit => {
            return derive_encode_struct_wrap(name, quote! {0});
        }
    };

    derive_encode_struct_wrap(
        name,
        quote! {
            let mut offset = 0;

            #(#field_inits)*

            offset
        },
    )
}

/// Full `EncodeRaw` expansion: the implementation, or compile errors for an
/// unsupported input.
fn expand_encode_raw(input: &DeriveInput) -> TokenStream2 {
    match supported_struct(input, "EncodeRaw") {
        Ok(data) => derive_encode_struct_impl(&input.ident, data),
        Err(errors) => errors,
    }
}

/// Implements `EncodeRaw` for a struct, field by field in declaration order.
///
/// The fields must have a fixed width: a `usize` or `isize` field, an enum,
/// and a union are refused with a compile error. A type alias of `usize` is
/// refused by the compiler, because `usize` does not implement the traits.
#[proc_macro_derive(EncodeRaw)]
pub fn derive_encode_raw(input: TokenStream) -> TokenStream {
    expand_encode_raw(&parse_macro_input!(input as DeriveInput)).into()
}

fn derive_decode_field(field: (usize, &Field)) -> TokenStream2 {
    let name = match field.1.ident {
        Some(ref d) => quote! {#d},
        None => {
            let l = Literal::usize_unsuffixed(field.0);
            quote! {#l}
        }
    };
    let ty = &field.1.ty;
    quote! {
        #name: <#ty as serialized_struct::DecodeRaw>::from_le_bytes_slices(bytes, offset)
    }
}

fn derive_decode_raw_wrap(name: &Ident, internal: impl Into<TokenStream2>) -> TokenStream2 {
    let internal = internal.into();
    quote! {
        impl serialized_struct::DecodeRaw for #name {
            fn from_le_bytes_slices(bytes: &[u8], offset:&mut usize) -> Self {
                #internal
            }
        }
    }
}
fn derive_decode_struct_impl(name: &Ident, s: &DataStruct) -> TokenStream2 {
    let field_inits = match &s.fields {
        syn::Fields::Named(ref f) => f.named.iter().enumerate().map(derive_decode_field),
        syn::Fields::Unnamed(ref f) => f.unnamed.iter().enumerate().map(derive_decode_field),
        syn::Fields::Unit => {
            return derive_decode_raw_wrap(name, quote! {Self{}});
        }
    };

    derive_decode_raw_wrap(
        name,
        quote! {
                    Self {
                        #(#field_inits),*
                    }
        },
    )
}
/// Full `DecodeRaw` expansion: the implementation, or compile errors for an
/// unsupported input.
fn expand_decode_raw(input: &DeriveInput) -> TokenStream2 {
    match supported_struct(input, "DecodeRaw") {
        Ok(data) => derive_decode_struct_impl(&input.ident, data),
        Err(errors) => errors,
    }
}

/// Implements `DecodeRaw` for a struct, field by field in declaration order.
///
/// The fields must have a fixed width: a `usize` or `isize` field, an enum,
/// and a union are refused with a compile error. A type alias of `usize` is
/// refused by the compiler, because `usize` does not implement the traits.
#[proc_macro_derive(DecodeRaw)]
pub fn derive_decode_raw(input: TokenStream) -> TokenStream {
    expand_decode_raw(&parse_macro_input!(input as DeriveInput)).into()
}

fn derive_serialized_field(field: (usize, &Field)) -> TokenStream2 {
    // let name = field.ident.as_ref().unwrap();
    let ty = &field.1.ty;
    let field_expr = quote! {
        <#ty as serialized_struct::SerializedStruct>::SIZE
    };
    if field.0 > 0 {
        quote! { + #field_expr }
    } else {
        field_expr
    }
}

fn derive_serialized_wrap(
    name: &Ident,
    internal: impl Into<TokenStream2>,
    encode_impl: &TokenStream2,
    decode_impl: &TokenStream2,
) -> TokenStream2 {
    let internal = internal.into();
    quote! {
        #encode_impl

        #decode_impl

        impl serialized_struct::SerializedStruct for #name {
            const SIZE:usize = #internal;
        }
    }
}
/// Full `SerializedStruct` expansion (also implementing `EncodeRaw` and
/// `DecodeRaw`): the implementations, or compile errors for an unsupported
/// input.
fn expand_serialized_struct(input: &DeriveInput) -> TokenStream2 {
    let data = match supported_struct(input, "SerializedStruct") {
        Ok(data) => data,
        Err(errors) => return errors,
    };
    let name = &input.ident;

    let encode_impl = derive_encode_struct_impl(name, data);
    let decode_impl = derive_decode_struct_impl(name, data);

    let field_inits = match &data.fields {
        syn::Fields::Named(ref f) => f.named.iter().enumerate().map(derive_serialized_field),
        syn::Fields::Unnamed(ref f) => f.unnamed.iter().enumerate().map(derive_serialized_field),
        syn::Fields::Unit => {
            return derive_serialized_wrap(name, quote! {0}, &encode_impl, &decode_impl);
        }
    };

    derive_serialized_wrap(name, quote! {#(#field_inits)*}, &encode_impl, &decode_impl)
}

/// Implements `EncodeRaw`, `DecodeRaw` and `SerializedStruct` for a struct.
/// `SIZE` is the sum of the `SIZE` of its fields.
///
/// The fields must have a fixed width: a `usize` or `isize` field, an enum,
/// and a union are refused with a compile error. A type alias of `usize` is
/// refused by the compiler, because `usize` does not implement the traits.
#[proc_macro_derive(SerializedStruct)]
pub fn derive_serialized_struct(input: TokenStream) -> TokenStream {
    expand_serialized_struct(&parse_macro_input!(input as DeriveInput)).into()
}

#[cfg(test)]
mod tests {
    use super::{
        expand_decode_raw, expand_encode_raw, expand_serialized_struct, pointer_sized_name,
        supported_struct,
    };

    fn parse(input: &str) -> syn::DeriveInput {
        syn::parse_str(input).unwrap()
    }

    /// Token strings have spaces between tokens; remove them to compare.
    fn compact(tokens: proc_macro2::TokenStream) -> String {
        tokens.to_string().replace(' ', "")
    }

    fn name_of(ty: &str) -> Option<&'static str> {
        pointer_sized_name(&syn::parse_str(ty).unwrap())
    }

    // F-PTRFLD-T-001
    #[test]
    fn detects_pointer_sized_types() {
        assert_eq!(name_of("usize"), Some("usize"));
        assert_eq!(name_of("isize"), Some("isize"));
        assert_eq!(name_of("core::primitive::usize"), Some("usize"));
        assert_eq!(name_of("::std::primitive::isize"), Some("isize"));
        assert_eq!(name_of("(usize)"), Some("usize"));
        // Types coming from `macro_rules!` expansions can be wrapped in an
        // invisible group.
        let grouped = syn::Type::Group(syn::TypeGroup {
            group_token: Default::default(),
            elem: Box::new(syn::parse_str("isize").unwrap()),
        });
        assert_eq!(pointer_sized_name(&grouped), Some("isize"));

        assert_eq!(name_of("u64"), None);
        assert_eq!(name_of("i32"), None);
        assert_eq!(name_of("Option<usize>"), None);
        assert_eq!(name_of("[usize; 2]"), None);
        assert_eq!(name_of("Index"), None);
        assert_eq!(name_of("::usize"), None);
        assert_eq!(name_of("other::primitive::usize"), None);
        assert_eq!(name_of("core::usize"), None);
        assert_eq!(name_of("<T as Trait>::usize"), None);
    }

    // F-PTRFLD-T-004
    #[test]
    fn rejects_only_structs_with_pointer_sized_fields() {
        let named = parse("struct A { a: u8, b: usize, c: isize }");
        let errors = supported_struct(&named, "SerializedStruct")
            .err()
            .unwrap()
            .to_string();
        assert_eq!(errors.matches("compile_error").count(), 2);
        assert!(errors.contains("`usize` field `b` of `A`"));
        assert!(errors.contains("`isize` field `c` of `A`"));

        let tuple = parse("struct B(u32, usize);");
        let errors = supported_struct(&tuple, "EncodeRaw")
            .err()
            .unwrap()
            .to_string();
        assert!(errors.contains("#[derive(EncodeRaw)]"));
        assert!(errors.contains("`usize` field `1` of `B`"));

        for accepted in ["struct C { a: u64 }", "struct D;"] {
            assert!(supported_struct(&parse(accepted), "DecodeRaw").is_ok());
        }
    }

    // F-PTRFLD-T-006
    #[test]
    fn expands_named_tuple_and_unit_structs() {
        let named = compact(expand_serialized_struct(&parse(
            "struct A { x: u8, y: u32 }",
        )));
        assert!(named.contains("implserialized_struct::EncodeRawforA"));
        assert!(named.contains("offset+=self.x.encode(&mutdata[offset..]);"));
        assert!(named
            .contains("x:<u8asserialized_struct::DecodeRaw>::from_le_bytes_slices(bytes,offset)"));
        assert!(named.contains(
            "constSIZE:usize=<u8asserialized_struct::SerializedStruct>::SIZE+<u32asserialized_struct::SerializedStruct>::SIZE;"
        ));

        let tuple = compact(expand_serialized_struct(&parse("struct B(u16, i64);")));
        assert!(tuple.contains("self.1.encode"));
        assert!(tuple.contains("1:<i64asserialized_struct::DecodeRaw>"));

        let unit = compact(expand_serialized_struct(&parse("struct C;")));
        assert!(unit.contains("constSIZE:usize=0;"));
        assert!(unit.contains("Self{}"));

        let encode = compact(expand_encode_raw(&parse("struct D { a: f32 }")));
        assert!(encode.contains("implserialized_struct::EncodeRawforD"));
        assert!(!encode.contains("DecodeRaw"));
        let unit_encode = compact(expand_encode_raw(&parse("struct E;")));
        assert!(unit_encode.contains("->usize{0}"));

        let decode = compact(expand_decode_raw(&parse("struct F(u8);")));
        assert!(decode.contains("implserialized_struct::DecodeRawforF"));
        assert!(!decode.contains("EncodeRaw"));
    }

    // F-PTRFLD-T-004
    #[test]
    fn expansions_report_pointer_sized_fields() {
        for expanded in [
            expand_serialized_struct(&parse("struct A { a: usize }")),
            expand_encode_raw(&parse("struct A { a: usize }")),
            expand_decode_raw(&parse("struct A { a: usize }")),
        ] {
            let text = compact(expanded);
            assert!(text.contains("compile_error"));
            assert!(!text.contains("implserialized_struct"));
        }
    }

    // F-PTRFLD-T-008
    #[test]
    fn expansions_reject_enums_and_unions() {
        type Expand = fn(&syn::DeriveInput) -> proc_macro2::TokenStream;
        let derives: [(&str, Expand); 3] = [
            ("SerializedStruct", expand_serialized_struct),
            ("EncodeRaw", expand_encode_raw),
            ("DecodeRaw", expand_decode_raw),
        ];
        for (derive_name, expand) in derives {
            for (source, described) in [
                ("enum A { X }", "`A` is an enum"),
                ("union B { x: u8 }", "`B` is a union"),
            ] {
                let text = expand(&parse(source)).to_string();
                assert_eq!(text.matches("compile_error").count(), 1, "{text}");
                let expected =
                    format!("#[derive({derive_name})] supports only structs, and {described}.");
                assert!(text.contains(&expected), "{text}");
                assert!(!text.contains("impl "), "{text}");
            }
        }
    }
}
