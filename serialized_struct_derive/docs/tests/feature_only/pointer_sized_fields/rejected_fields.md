---
type: test
short_name: REJFIELD
status: approved
features:
  - ../../../features/single/pointer_sized_fields.md
verified_commit: cb52a4e
---

# Rejection of pointer-sized fields

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.2
- **Short description:** The derive macros refuse `usize` and `isize` fields at
  compile time, with a message that tells the user what to do.

## Table of contents

- [Overview](#overview)
- [Revisions](#revisions)
- [Interface under test](#interface-under-test)
- [Setup](#setup)
- [Test cases](#test-cases)
- [Test results](#test-results)
- [Run notes](#run-notes)
- [Out of scope](#out-of-scope)

## Overview

These types are 4 bytes on some targets and 8 on others, so a record using them
could not be exchanged between platforms.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|
| 0.2 | 2026-12-23 | `Olographik` | Modified `BBT-REJFIELD-TC-008` and added `BBT-REJFIELD-TC-009`: enums and unions are refused with a compile error that names the derive used. |

## Interface under test

```rust
// crate serialized_struct_derive
#[derive(SerializedStruct)]   // implements EncodeRaw, DecodeRaw, SerializedStruct
#[derive(EncodeRaw)]          // implements EncodeRaw only
#[derive(DecodeRaw)]          // implements DecodeRaw only
// The generated code needs the name `serialized_struct` in scope: a dependency
// on the crate `serialized_struct` is enough.

// crate serialized_struct
pub trait SerializedStruct { const SIZE: usize; /* ... */ }
```

## Setup

- **Environment:** Linux, macOS, or Windows, with a stable Rust toolchain
  (1.89 or later) and access to crates.io.
- **Product:** Create an empty Cargo package outside the product, with edition
  2024 and the dependencies below, where `<product>` is the folder of the
  product. Write each case as a test of this package and run `cargo test`.

  ```toml
  [dependencies]
  anyhow = "1"
  tempfile = "3"
  serialized_struct = { path = "<product>/serialized_struct" }
  serialized_struct_derive = { path = "<product>/serialized_struct_derive" }
  ```
- **Data:** Given in each case. Each case uses its own temporary folder when it
  needs files. Unless stated otherwise, letters and digits given as file
  content or rows are ASCII bytes.
- **Cleanup:** Remove the package and the temporary folders.

## Test cases

| ID | Requirement IDs | Behavior verified |
|---|---|---|
| `BBT-REJFIELD-TC-001` | `F-PTRFLD-FR-001`, `F-PTRFLD-FR-003`, `F-PTRFLD-FR-004` | A named `usize` field is rejected with a helpful message. |
| `BBT-REJFIELD-TC-002` | `F-PTRFLD-FR-002`, `F-PTRFLD-FR-003`, `F-PTRFLD-FR-005` | A tuple field is reported by its index. |
| `BBT-REJFIELD-TC-003` | `F-PTRFLD-FR-004` | Each offending field has its own error. |
| `BBT-REJFIELD-TC-004` | `F-PTRFLD-FR-005` | The rule applies to the separate derives. |
| `BBT-REJFIELD-TC-005` | `F-PTRFLD-FR-001`, `F-PTRFLD-FR-002` | Qualified spellings are recognized. |
| `BBT-REJFIELD-TC-006` | `F-PTRFLD-LP-001`, `F-PTRFLD-DS-001` | An alias does not bypass the rule. |
| `BBT-REJFIELD-TC-007` | `F-PTRFLD-DS-002` | Accepted records are unchanged. |
| `BBT-REJFIELD-TC-008` | `F-PTRFLD-FR-007` | Enums are refused with a helpful message. |
| `BBT-REJFIELD-TC-009` | `F-PTRFLD-FR-007` | Every derive names itself when it refuses an enum or a union. |

### `BBT-REJFIELD-TC-001`

- **Preconditions:** Each case is a separate binary target, compiled with
  `cargo build --bin <name>`.
- **Steps:**
  1. Compile:

     ```rust
     use serialized_struct_derive::SerializedStruct;

     #[derive(SerializedStruct)]
     struct Row {
         time: u64,
         index: usize,
     }

     fn main() {}
     ```
- **Expected result:** Compilation fails. Besides cargo's closing
  `could not compile` line, the output has exactly one error. It names
  `SerializedStruct`, `usize`, `index`, and `Row`, suggests a fixed-width type
  such as `u64` and a hand-written implementation, and its location is the type
  `usize` on the line `index: usize`.

### `BBT-REJFIELD-TC-002`

- **Preconditions:** As above.
- **Steps:**
  1. Compile `#[derive(SerializedStruct)] struct Pair(u32, isize);` with an
     empty `main`.
- **Expected result:** Compilation fails. The error names `isize`, the field
  `1`, and `Pair`.

### `BBT-REJFIELD-TC-003`

- **Preconditions:** As above.
- **Steps:**
  1. Compile
     `#[derive(SerializedStruct)] struct Two { a: usize, b: u8, c: isize }`
     with an empty `main`.
- **Expected result:** Compilation fails. Besides cargo's closing line, there
  are exactly two errors, one for the field `a` and one for the field `c`.

### `BBT-REJFIELD-TC-004`

- **Preconditions:** As above.
- **Steps:**
  1. Compile a struct with a field `len: usize` and
     `#[derive(serialized_struct_derive::EncodeRaw)]`.
  2. Compile the same struct with
     `#[derive(serialized_struct_derive::DecodeRaw)]`.
- **Expected result:** Both fail. The first error names `EncodeRaw` and the
  second names `DecodeRaw`.

### `BBT-REJFIELD-TC-005`

- **Preconditions:** As above.
- **Steps:**
  1. Compile a struct with one field for each of these types, one binary per
     type: `core::primitive::usize`, `std::primitive::usize`,
     `::core::primitive::usize`, `::std::primitive::isize`, `(usize)`.
- **Expected result:** Every compilation fails with the message described in
  the first case.

### `BBT-REJFIELD-TC-006`

- **Preconditions:** As above.
- **Steps:**
  1. Compile
     `type Index = usize; #[derive(SerializedStruct)] struct Row { index: Index }`
     with an empty `main`.
- **Expected result:** Compilation fails, with the compiler's error that a
  trait is not implemented for `usize`.

### `BBT-REJFIELD-TC-007`

- **Preconditions:** As above.
- **Steps:**
  1. Derive `SerializedStruct` on `struct A { x: u8, y: u32 }`,
     `struct B(u16, i64);`, and `struct C;`.
  2. Print the `SIZE` of each.
- **Expected result:** It compiles and prints 5, 10, and 0.

### `BBT-REJFIELD-TC-008`

- **Preconditions:** As above.
- **Steps:**
  1. Compile:

     ```rust
     use serialized_struct_derive::SerializedStruct;

     #[derive(SerializedStruct)]
     enum Mode {
         Slow,
         Fast,
     }

     fn main() {}
     ```
- **Expected result:** Compilation fails. Besides cargo's closing
  `could not compile` line, the output has exactly one error. It contains
  `#[derive(SerializedStruct)] supports only structs`, names `Mode` and says
  that it is an enum, suggests a struct and a hand-written implementation, and
  its location is the name `Mode` on the line `enum Mode {`. The output does
  not contain `panicked`.

### `BBT-REJFIELD-TC-009`

- **Preconditions:** As above.
- **Steps:**
  1. Compile `#[derive(serialized_struct_derive::EncodeRaw)] enum E { X }` with
     an empty `main`.
  2. Compile `#[derive(serialized_struct_derive::DecodeRaw)] enum E { X }` with
     an empty `main`.
  3. Compile each of the three derives on `union U { a: u32, b: f32 }` with an
     empty `main`, one binary per derive.
- **Expected result:** Each of the five compilations fails with exactly one
  error, besides cargo's closing line. It contains
  `#[derive(NAME)] supports only structs`, where `NAME` is the derive used in
  that binary, and says that `E` is an enum or that `U` is a union. No output
  contains `panicked`.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-REJFIELD-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-REJFIELD-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-REJFIELD-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-REJFIELD-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-REJFIELD-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-REJFIELD-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-REJFIELD-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-REJFIELD-TC-008` | — | — | ⏳ Not run |
| `BBT-REJFIELD-TC-009` | — | — | ⏳ Not run |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- For an enum, the message names `EncodeRaw` although the derive is
  `SerializedStruct`, and is reported as a panic of the macro. The expected
  text is present, so the case passed.
- `BBT-REJFIELD-TC-008` was modified after this run and must be run again.
- Failed cases: none.

## Out of scope

- The exact wording of the compiler's own errors, which changes between Rust
  versions.
