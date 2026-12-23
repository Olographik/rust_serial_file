---
type: feature
short_name: PTRFLD
status: done
road_maps: []
verified_commit: 2fc83bf
---

# Pointer-Sized Fields

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.6
- **Short description:** Make the derive macros reject `usize` and `isize`
  struct fields with a clear compile error, because their size depends on the
  target and serialized records must have the same layout on every platform.

## Table of contents

- [Overview](#overview)
- [Revisions](#revisions)
- [Goals and scope](#goals-and-scope)
- [Assumptions and dependencies](#assumptions-and-dependencies)
- [Requirements](#requirements)
- [Public API](#public-api)
- [Errors and failure behavior](#errors-and-failure-behavior)
- [Safety and security](#safety-and-security)
- [Compatibility](#compatibility)
- [Performance and resource use](#performance-and-resource-use)
- [Phases](#phases)
  - [Phase planning and reflection](#phase-planning-and-reflection)
  - [Current implementation checklist](#current-implementation-checklist)
- [Testing and acceptance criteria](#testing-and-acceptance-criteria)
- [Code coverage](#code-coverage)
- [Out of scope](#out-of-scope)

## Overview

`serialized_struct_derive` provides `#[derive(SerializedStruct)]`,
`#[derive(EncodeRaw)]` and `#[derive(DecodeRaw)]`. Each field is encoded
through its own `EncodeRaw`/`DecodeRaw` implementation and `SIZE` is the sum of
the fields' `SIZE`. `usize` and `isize` have the target's pointer width:
4 bytes on `wasm32`, 8 bytes on 64-bit hosts. A record using them would have a
different `SIZE` and layout on the WebAssembly browser client and on the host
server, which defeats the purpose of these records: a platform-independent
byte format.

Revision 0.1 planned to widen such fields to 64 bits. They are rejected
instead: the derive reports a compile error on each `usize`/`isize` field,
telling the user to use a fixed-width type or to write the encoding by hand.
The `serialized_struct` crate also stops implementing the traits for `usize`
and `isize` (`F-RAWENC-DS-004` in
[encode_decode_raw.md](../../../../serialized_struct/docs/features/single/encode_decode_raw.md),
`F-SSCRATE-FR-002` in
[serialized_struct_crate.md](../../../../serialized_struct/docs/features/single/serialized_struct_crate.md)),
so every way of encoding them fails at compile time.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|
| 0.2 | 2026-11-25 | Olographik | Planning reflection: panic in the raw decoder confirmed; clarified that `try_decode` is the path used by `StructFile`. No requirement changed. |
| 0.3 | 2026-11-25 | Olographik | Design changed from widening `usize`/`isize` fields to rejecting them at compile time. Modified `F-PTRFLD-FR-001` to `F-PTRFLD-FR-004`, `F-PTRFLD-DS-001`, `F-PTRFLD-DS-002`, `F-PTRFLD-LP-001`, `F-PTRFLD-LP-002`. Removed `F-PTRFLD-FR-006` (range-checked `try_decode`) and `F-PTRFLD-DS-003` (raw decode panic), which no longer apply. Tests `F-PTRFLD-T-002` to `F-PTRFLD-T-006` redefined, `F-PTRFLD-T-007` added. Phases `F-PTRFLD-P-002` redefined. Implemented, with results, coverage and reflection. |
| 0.4 | 2026-12-23 | `Olographik` | No behavior changed. Moved from `serialized_struct_derive/doc/requirements/pointer_sized_fields.md` and converted to the feature document format: YAML header, unique IDs (`PSF-SSD-FR-…` became `F-PTRFLD-FR-…`, likewise `DS`; `PSF-SSD-RS-…` became `F-PTRFLD-LP-…`; `P-…` and `T-…` became `F-PTRFLD-P-…` and `F-PTRFLD-T-…`). Statements about the workspace that were no longer true were corrected. All tests and the coverage were run again. |
| 0.5 | 2026-12-23 | `Olographik` | No behavior changed. Black-box tests were written in their own documents. |
| 0.6 | 2026-12-23 | `Olographik` | Enums and unions are refused with a normal compile error that names the derive used, instead of a panic of the macro. Added `F-PTRFLD-FR-007`, `F-PTRFLD-T-008`, `F-PTRFLD-T-009`. Modified `F-PTRFLD-T-006`. Added phase `F-PTRFLD-P-003`; the closing phases became `F-PTRFLD-P-004` and `F-PTRFLD-P-005` and must be redone. |

## Goals and scope

### Goals

- A struct with a `usize` or `isize` field does not compile with any of the
  three derives.
- The compile error points at the field and says what to do instead.
- An enum or a union is refused by a compile error that names the derive the
  user wrote and points at the type.
- Structs without such fields expand exactly as before.

### Scope

- `serialized_struct_derive/src/lib.rs`: the three derives, for named and
  tuple structs, and their refusal of enums and unions.
- Related change in another module (own documents): removal of the
  `usize`/`isize` trait implementations in `serialized_struct`.
- Unchanged: code generated for every other field type.

## Assumptions and dependencies

- Detection is syntactic (the proc macro sees tokens, not resolved types).
  Anything it cannot recognize by name still fails, because the
  `serialized_struct` crate has no `usize`/`isize` implementations.
- Dependencies unchanged: `syn` 2, `quote`, `proc-macro2`. The end-to-end
  compile-fail tests use `trybuild` as a dev-dependency of `serialized_struct`.
- The generated code refers to `serialized_struct::…` as before (see
  `F-SSCRATE-LP-003` in
  [serialized_struct_crate.md](../../../../serialized_struct/docs/features/single/serialized_struct_crate.md)).

## Requirements

### Functional requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-PTRFLD-FR-001` | A field whose type is the path `usize` (also written `core::primitive::usize`, `std::primitive::usize`, `::core::primitive::usize`, `::std::primitive::usize`, or wrapped in parentheses or an invisible macro group) shall make the derive emit a compile error. | 0.3 |
| `F-PTRFLD-FR-002` | The same applies to `isize`, with the same accepted spellings. | 0.3 |
| `F-PTRFLD-FR-003` | The error shall be attached to the field's type and say which derive, which primitive, which field (name, or index for tuple structs) and which struct, and suggest a fixed-width type (for example `u64` or `i64`) or a hand-written `EncodeRaw`, `DecodeRaw` and `SerializedStruct` implementation. | 0.3 |
| `F-PTRFLD-FR-004` | One error shall be reported per offending field, and no trait implementation shall be generated for a struct with such a field. | 0.3 |
| `F-PTRFLD-FR-005` | The rule applies to the three derives (`SerializedStruct`, `EncodeRaw`, `DecodeRaw`) and to named and tuple structs. | 0.1 |
| `F-PTRFLD-FR-006` | **Removed.** It required a range check in the generated `try_decode`. No range check is needed since `usize` and `isize` fields are rejected at compile time. | 0.3 |
| `F-PTRFLD-FR-007` | On an enum or a union, each of the three derives shall emit exactly one compile error, attached to the name of the type, and generate no implementation. The macro shall not panic. The error shall contain `supports only structs`, name the derive the user wrote, the type, and its kind (enum or union), and suggest a struct or a hand-written `EncodeRaw`, `DecodeRaw` and `SerializedStruct` implementation. | 0.6 |

### Data and serialization

| ID | Requirement | Revision |
|---|---|---|
| `F-PTRFLD-DS-001` | A derived record never contains a field whose width depends on the target, so its `SIZE` and byte layout are the same on every platform. | 0.3 |
| `F-PTRFLD-DS-002` | For structs without `usize`/`isize` fields, the generated code, `SIZE` and bytes are unchanged. | 0.3 |
| `F-PTRFLD-DS-003` | **Removed.** It required the raw decoder to panic on an out-of-range value, which can no longer occur. | 0.3 |

### Language and platform requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-PTRFLD-LP-001` | Type aliases (`type Index = usize;`), `usize` inside other types (`Option<usize>`, arrays, generics) and nested structs are not recognized by name. They still fail to compile, with the compiler's "trait not implemented" error, because `usize`/`isize` do not implement the traits. The crate documentation shall say so. | 0.3 |
| `F-PTRFLD-LP-002` | No `unsafe` code. Each derive's expansion shall be a plain function over `syn::DeriveInput`, so it can be unit tested; the `#[proc_macro_derive]` functions only parse and delegate. | 0.3 |
| `F-PTRFLD-LP-003` | Edition and dependencies of `serialized_struct_derive` unchanged. | 0.1 |

## Public API

No new public item. A struct such as

```rust
#[derive(SerializedStruct)]
struct Row { time: u64, index: usize }
```

fails to compile with:

```text
error: #[derive(SerializedStruct)] does not support the `usize` field `index` of `Row`: its size depends on the target platform. Use a fixed-width type (for example `u64` or `i64`), or implement `EncodeRaw`, `DecodeRaw` and `SerializedStruct` by hand for this struct.
 --> src/main.rs:4:12
  |
4 |     index: usize,
  |            ^^^^^
```

An enum or a union, such as

```rust
#[derive(SerializedStruct)]
enum Mode { Slow, Fast }
```

fails to compile with:

```text
error: #[derive(SerializedStruct)] supports only structs, and `Mode` is an enum. Use a struct, or implement `EncodeRaw`, `DecodeRaw` and `SerializedStruct` by hand for this type.
 --> src/main.rs:4:6
  |
4 | enum Mode { Slow, Fast }
  |      ^^^^
```

A user who needs `usize` in memory implements the three traits on the record
by hand and chooses the stored width (for example `u64`, with a checked
conversion on decode).

## Errors and failure behavior

- Failures are compile errors only; nothing changes at run time.
- Enums and unions are refused with the error of `F-PTRFLD-FR-007`. Before
  revision 0.6 the macro panicked, and `#[derive(SerializedStruct)]` named
  `EncodeRaw` in its message.

## Safety and security

- None: no `unsafe` code is generated or used.

## Compatibility

- Breaking for any downstream record that derives the traits with a
  `usize`/`isize` field: it no longer compiles and must switch to a
  fixed-width type or a hand-written implementation. None exists in this
  workspace.
- Enums and unions did not compile before revision 0.6 either. Only the text
  and the location of the error change.
- Data compatibility: unaffected for every record that still compiles
  (`F-PTRFLD-DS-002`).

## Performance and resource use

- No run-time effect. The extra check is a scan of the field types at
  compile time.

## Phases

### Phase planning and reflection

| Phase ID | Phase and implementation steps | Dependencies | Completion criteria |
|---|---|---|---|
| `F-PTRFLD-P-001` | **Detection helper:** function recognizing the accepted `usize`/`isize` paths in a `syn::Type`. | None | Unit tests of the helper pass (`F-PTRFLD-T-001`). |
| `F-PTRFLD-P-002` | **Compile errors:** emit one spanned error per offending field in each derive, move expansions into testable functions, add `trybuild` and `compile_fail` tests. | `F-PTRFLD-P-001`, and the `serialized_struct` crate extraction. | `F-PTRFLD-T-002` to `F-PTRFLD-T-007` pass. |
| `F-PTRFLD-P-003` | **Enums and unions:** replace the panics by one spanned error, built from the name of the derive, before any code is generated. | `F-PTRFLD-P-002` | `F-PTRFLD-T-006`, `F-PTRFLD-T-008` and `F-PTRFLD-T-009` pass, and no `panic!` remains in the expansions. |
| `F-PTRFLD-P-004` | **Coverage:** run the tests with coverage for the touched files only and record the results in [Code coverage](#code-coverage). | `F-PTRFLD-P-001` to `F-PTRFLD-P-003` | Coverage is measured for every touched file, the results are recorded, and any uncovered code is justified. |
| `F-PTRFLD-P-005` | **Documentation:** update this document and the code comments of the touched files (derive docs list what is and is not detected). | `F-PTRFLD-P-004` | The document matches the implemented behavior and test results; public items in the touched files have up-to-date doc comments. |

### Current implementation checklist

- [x] `F-PTRFLD-P-001` — Pointer-sized type detection — Done
- [x] `F-PTRFLD-P-002` — Compile errors for pointer-sized fields — Done
- [x] `F-PTRFLD-P-003` — Compile errors for enums and unions — Done
- [x] `F-PTRFLD-P-004` — Coverage of touched files — Done
- [x] `F-PTRFLD-P-005` — Documentation update — Done

**Planning reflection (complete before implementation):**

- Detection is isolated so it can be tested without expanding code.
- Revision 0.3: rejecting is simpler and safer than widening. No run-time
  range check or panic is needed, and the layout question cannot come back
  through `StructFile<usize>`, since the primitive implementations are gone
  too.
- Revision 0.6: the check runs first in each expansion, with the name of the
  derive the user wrote. This is what `#[derive(SerializedStruct)]` lacked, as
  it reuses the generators of the two other derives.

**Implementation reflection (update as work progresses):**

- Implemented on 2026-11-25. `F-PTRFLD-P-002` changed from "widen to 64 bits" to
  "reject" before any widening code was written; no phase was added.
- The `trybuild` test for a type alias was dropped: its expected output was
  the compiler's own trait-error text, which changes between Rust versions.
  The alias case is covered by a `compile_fail` doc test in
  `serialized_struct/src/lib.rs` instead, which only requires that it fails.
- To make the generators testable, each derive's expansion moved into
  `expand_encode_raw`, `expand_decode_raw` and `expand_serialized_struct`
  (`F-PTRFLD-LP-002`). The generated code itself did not change.
- Phase `F-PTRFLD-P-003` was added in revision 0.6, after the first run of the
  black-box tests showed that the error for an enum was a panic naming the
  wrong derive. The two closing phases were renumbered.
- One function, `supported_struct`, now makes both checks (kind of type, then
  pointer-sized fields) before any code is generated. The generators receive a
  struct, so they no longer have a case for enums and unions.

## Testing and acceptance criteria

### Tests

Unit and integration tests. The black-box tests of this feature have their own
documents.

| Test ID | Requirement IDs | Description | Success requirements |
|---|---|---|---|
| `F-PTRFLD-T-001` | `F-PTRFLD-FR-001`, `F-PTRFLD-FR-002`, `F-PTRFLD-LP-001` | Detection helper on `usize`, `isize`, `core::primitive::usize`, `::std::primitive::isize`, `(usize)`, a grouped `isize`, and on `u64`, `i32`, `Option<usize>`, `[usize; 2]`, alias `Index`, `::usize`, `other::primitive::usize`, `core::usize`, `<T as Trait>::usize`. | The first six are detected, the others are not. |
| `F-PTRFLD-T-002` | `F-PTRFLD-FR-001`, `F-PTRFLD-FR-003`, `F-PTRFLD-FR-005` | `trybuild`: `#[derive(SerializedStruct)]` on a named struct with a `usize` field. | Fails with the expected message, pointing at the field type. |
| `F-PTRFLD-T-003` | `F-PTRFLD-FR-002`, `F-PTRFLD-FR-003`, `F-PTRFLD-FR-005` | `trybuild`: tuple struct with a `core::primitive::isize` field. | Fails with the field index `1` in the message. |
| `F-PTRFLD-T-004` | `F-PTRFLD-FR-004`, `F-PTRFLD-FR-005` | `trybuild`: `#[derive(EncodeRaw)]` and `#[derive(DecodeRaw)]` alone on structs with `usize` / `isize` fields; unit test with two offending fields. | One error per field, naming the derive used; no implementation generated. |
| `F-PTRFLD-T-005` | `F-PTRFLD-LP-001`, `F-PTRFLD-DS-001` | `compile_fail` doc test: field typed with an alias of `usize`. | Does not compile. |
| `F-PTRFLD-T-006` | `F-PTRFLD-DS-002`, `F-PTRFLD-LP-002` | Unit tests of the expansions on named, tuple and unit structs. | Generated code as before. |
| `F-PTRFLD-T-007` | `F-PTRFLD-DS-001`, `F-PTRFLD-DS-002` | Existing derive users still compile and pass: `serialized_struct`, `rust_serial_file`, `rust_python_file` tests; `cargo build --tests --features derive --target wasm32-unknown-unknown` in `serialized_struct`; clippy. | All pass; no new warning. |
| `F-PTRFLD-T-008` | `F-PTRFLD-FR-007` | Unit tests: the three expansions on an enum and on a union. | Exactly one compile error for each, naming the derive, the type and its kind; no implementation; no panic. |
| `F-PTRFLD-T-009` | `F-PTRFLD-FR-007` | `trybuild`: `#[derive(SerializedStruct)]` on an enum, `#[derive(EncodeRaw)]` on an enum, `#[derive(DecodeRaw)]` on a union. | Fails with the expected messages, pointing at the name of the type. |

#### Test location

| Test ID | File | Test name |
|---|---|---|
| `F-PTRFLD-T-001` | `serialized_struct_derive/src/lib.rs` (unit tests) | `detects_pointer_sized_types` |
| `F-PTRFLD-T-002` | `serialized_struct/tests/compile_fail.rs` + `tests/ui/usize_field.rs` | `pointer_sized_fields_are_rejected` |
| `F-PTRFLD-T-003` | `serialized_struct/tests/compile_fail.rs` + `tests/ui/isize_tuple_field.rs` | `pointer_sized_fields_are_rejected` |
| `F-PTRFLD-T-004` | `serialized_struct/tests/compile_fail.rs` + `tests/ui/raw_derives_usize.rs`; `serialized_struct_derive/src/lib.rs` | `pointer_sized_fields_are_rejected`, `rejects_only_structs_with_pointer_sized_fields`, `expansions_report_pointer_sized_fields` |
| `F-PTRFLD-T-005` | `serialized_struct/src/lib.rs` (crate doc test) | `compile_fail` block on `type Index = usize` |
| `F-PTRFLD-T-006` | `serialized_struct_derive/src/lib.rs` (unit tests) | `expands_named_tuple_and_unit_structs` |
| `F-PTRFLD-T-007` | Workspace (`cargo test` in each crate) and shell check | all |
| `F-PTRFLD-T-008` | `serialized_struct_derive/src/lib.rs` (unit tests) | `expansions_reject_enums_and_unions` |
| `F-PTRFLD-T-009` | `serialized_struct/tests/compile_fail.rs` + `tests/ui/enums_and_unions.rs` | `enums_and_unions_are_rejected` |

#### Test results

| Test ID | Date of run | Git hash | Status |
|---|---|---|---|
| `F-PTRFLD-T-001` | 2026-12-23 | `2fc83bf` | ✅ Success |
| `F-PTRFLD-T-002` | 2026-12-23 | `2fc83bf` | ✅ Success |
| `F-PTRFLD-T-003` | 2026-12-23 | `2fc83bf` | ✅ Success |
| `F-PTRFLD-T-004` | 2026-12-23 | `2fc83bf` | ✅ Success |
| `F-PTRFLD-T-005` | 2026-12-23 | `2fc83bf` | ✅ Success |
| `F-PTRFLD-T-006` | 2026-12-23 | `2fc83bf` | ✅ Success |
| `F-PTRFLD-T-007` | 2026-12-23 | `2fc83bf` | ✅ Success |
| `F-PTRFLD-T-008` | 2026-12-23 | `2fc83bf` | ✅ Success |
| `F-PTRFLD-T-009` | 2026-12-23 | `2fc83bf` | ✅ Success |

#### Notes

- Latest run (2026-12-23, `2fc83bf`): all the commands below. All tests passed.
- Commands: `cargo test` in `serialized_struct_derive/` (5 unit tests);
  `cargo test --all-features` in `serialized_struct/` (17 tests, including
  two `trybuild` runs and 3 `compile_fail` doc tests); `cargo test` in
  `rust_serial_file/` (242), `rust_python_file/` (7) and `sqlite_bench/` (11);
  `cargo clippy --all-targets` clean in the touched crates (the one `rust_python_file`
  warning, `needless_range_loop` in `src/file/mod.rs`, predates this work).
- The expected compiler output is stored in
  `serialized_struct/tests/ui/*.stderr`; regenerate with `TRYBUILD=overwrite
  cargo test --features derive --test compile_fail` after an intended message
  change.

#### Warning notes

- None.

### Acceptance criteria

1. A derived struct with a `usize`/`isize` field does not compile, and the
   error says why and what to do.
2. A derived enum or union does not compile, and the error names the derive
   used and points at the type.
3. Structs without such fields are unchanged.
4. `cargo fmt`, `cargo clippy`, build and tests pass.

## Code coverage

### Current coverage results

- **Tool and command:** `cargo llvm-cov --all-targets --summary-only`
  (`cargo-llvm-cov` 0.9.2) in `serialized_struct_derive/`. Branch coverage is
  `N/A` because it needs a nightly compiler.
- **Date of run:** 2026-12-23
- **Git hash:** `2fc83bf`

| File name | Function coverage | Line coverage | Region coverage | Branch coverage |
|---|---|---|---|---|
| `serialized_struct_derive/src/lib.rs` | 89.29% (25/28) | 96.51% (249/258) | 96.79% (453/468) | N/A |

### Coverage notes

- **`serialized_struct_derive/src/lib.rs`:** `derive_encode_raw`,
  `derive_decode_raw` and `derive_serialized_struct` (3 functions, 9 lines)
  are not covered. They take a `proc_macro::TokenStream`, which only exists
  while the compiler runs a macro, so unit tests cannot call them; when the
  compiler runs them for other crates' tests, coverage is not recorded. They
  only parse the input and call the `expand_*` functions, which are covered.
  Branch coverage is `N/A` (needs a nightly toolchain).

## Out of scope

- Widening `usize`/`isize` to 64 bits automatically (the revision 0.1 design),
  rejected in revision 0.3.
- A field attribute to choose a stored width for a `usize` field (for example
  `#[serialized(as = "u64")]`). Could be added later if hand-written
  implementations become common. Decision: Olographik.
- Encoding enums or unions through a derive. They can still be encoded by hand.
