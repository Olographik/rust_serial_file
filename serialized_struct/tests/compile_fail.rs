//! Types that the derives do not support fail to compile with a helpful error.
#![cfg(feature = "derive")]

// F-PTRFLD-T-002, F-PTRFLD-T-003, F-PTRFLD-T-004
#[test]
fn pointer_sized_fields_are_rejected() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/usize_field.rs");
    cases.compile_fail("tests/ui/isize_tuple_field.rs");
    cases.compile_fail("tests/ui/raw_derives_usize.rs");
}

// F-PTRFLD-T-009
#[test]
fn enums_and_unions_are_rejected() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/enums_and_unions.rs");
}
