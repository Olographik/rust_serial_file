---
type: test
short_name: SHAREREC
status: done
features:
  - ../../../features/single/serialized_struct_crate.md
verified_commit: cb52a4e
---

# Sharing records with WebAssembly

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** The `serialized_struct` crate can be used alone,
  including for WebAssembly, and its records are accepted by
  `rust_serial_file`.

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

A browser client must be able to share record types with a server without
depending on the file library or on a random generator.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```rust
// crate serialized_struct, cargo feature `derive` (off by default)
pub trait EncodeRaw { fn encode(&self, data: &mut [u8]) -> usize; }
pub trait DecodeRaw {
    fn from_le_bytes_slices(data: &[u8], offset: &mut usize) -> Self;
    fn from_le_bytes_only(data: &[u8]) -> Self where Self: Sized;
}
pub trait SerializedStruct: DecodeRaw + EncodeRaw {
    const SIZE: usize;
    fn try_encode(&self, data: &mut [u8]) -> anyhow::Result<usize> where Self: Sized;
    fn try_decode(data: &[u8]) -> anyhow::Result<Self> where Self: Sized;
}
// With feature `derive`, `use serialized_struct::SerializedStruct;` also
// imports the derive macro #[derive(SerializedStruct)].

pub struct BlobRef { pub offset: u64, pub len: u32 }   // implements SerializedStruct
impl BlobRef { pub const EMPTY: Self; }                 // offset 0, len 0

// crate rust_serial_file re-exports it as rust_serial_file::serialized_struct
// crate rust_serial_file, file::struct_file
impl<T: SerializedStruct> StructFile<T> {
    pub fn open_or_create(path: impl AsRef<Path>, data_offset: u64) -> anyhow::Result<Self>;
    pub fn read_value_at(&self, index: usize) -> anyhow::Result<T>;
}
// adapter::abstract_serial_write::SerialDataWriter (trait to import)
fn serial_write(&mut self, value: T) -> anyhow::Result<()>;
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
  serialized_struct = { path = "<product>/serialized_struct", features = ["derive"] }
  rust_serial_file = { path = "<product>/rust_serial_file" }
  serialized_struct_derive = { path = "<product>/serialized_struct_derive" }
  ```
- **Data:** Given in each case. Each case uses its own temporary folder when it
  needs files. Unless stated otherwise, letters and digits given as file
  content or rows are ASCII bytes.
- **Cleanup:** Remove the package and the temporary folders.

## Test cases

| ID | Requirement IDs | Behavior verified |
|---|---|---|
| `BBT-SHAREREC-TC-001` | `F-SSCRATE-FR-001`, `F-SSCRATE-FR-006`, `F-SSCRATE-DS-001` | A record is derived with one import. |
| `BBT-SHAREREC-TC-002` | `F-SSCRATE-FR-003` | The crate builds for WebAssembly. |
| `BBT-SHAREREC-TC-003` | `F-SSCRATE-LP-002` | The WebAssembly build pulls no random generator. |
| `BBT-SHAREREC-TC-004` | `F-SSCRATE-FR-005`, `F-SSCRATE-FR-007` | A record derived from the new crate is accepted by the file library. |
| `BBT-SHAREREC-TC-005` | `F-SSCRATE-FR-004`, `F-SSCRATE-FR-007`, `F-SSCRATE-LP-003` | The former import path still works. |
| `BBT-SHAREREC-TC-006` | `F-SSCRATE-DS-003` | Checked methods report short buffers on derived records. |
| `BBT-SHAREREC-TC-007` | `F-SSCRATE-FR-008` | `BlobRef` has a fixed 12-byte layout. |
| `BBT-SHAREREC-TC-008` | `F-SSCRATE-FR-002`, `F-SSCRATE-DS-002` | `usize` is not encodable. |

### `BBT-SHAREREC-TC-001`

- **Preconditions:** None.
- **Steps:**
  1. Write `use serialized_struct::SerializedStruct;` and derive
     `SerializedStruct` on
     `struct Sample { tag: u8, count: u32, delta: i64, value: f64 }`.
  2. Encode `Sample { tag: 0x12, count: 0x3456789A, delta: -2, value: 1.5 }`
     with `try_encode` into 21 bytes, then decode it.
- **Expected result:** It compiles. `Sample::SIZE` is 21. The bytes are
  `12 9A 78 56 34 FE FF FF FF FF FF FF FF 00 00 00 00 00 00 F8 3F`. The decoded
  fields equal the original ones.

### `BBT-SHAREREC-TC-002`

- **Preconditions:** The target is installed:
  `rustup target add wasm32-unknown-unknown`.
- **Steps:**
  1. In a package that depends on `serialized_struct` only, without features,
     run `cargo build --target wasm32-unknown-unknown`.
  2. Repeat with the feature `derive` and the `Sample` struct of the first case
     in `src/lib.rs`.
- **Expected result:** Both builds succeed.

### `BBT-SHAREREC-TC-003`

- **Preconditions:** The package of the previous case.
- **Steps:**
  1. Run `cargo tree --target wasm32-unknown-unknown -e normal`.
- **Expected result:** No line contains `rand`, `getrandom`, or `utils`.

### `BBT-SHAREREC-TC-004`

- **Preconditions:** None.
- **Steps:**
  1. With `Sample` derived as in the first case, open
     `StructFile::<Sample>::open_or_create(path, 0)` in a temporary directory,
     append one sample with `serial_write`, and read it with
     `read_value_at(0)`.
- **Expected result:** It compiles and the values are equal. The file is 21
  bytes long.

### `BBT-SHAREREC-TC-005`

- **Preconditions:** A module separate from the previous cases.
- **Steps:**
  1. Write `use rust_serial_file::serialized_struct;` and derive with
     `serialized_struct_derive::SerializedStruct` on `struct Pair(u16, i16)`.
  2. Encode `Pair(0x0102, -1)` with
     `rust_serial_file::serialized_struct::SerializedStruct::try_encode`.
- **Expected result:** It compiles and the bytes are `02 01 FF FF`.

### `BBT-SHAREREC-TC-006`

- **Preconditions:** The `Sample` struct.
- **Steps:**
  1. Call `try_encode` on a 20-byte buffer and `Sample::try_decode` on 20
     bytes.
- **Expected result:** Both return an error; neither panics.

### `BBT-SHAREREC-TC-007`

- **Preconditions:** None.
- **Steps:**
  1. Encode `BlobRef { offset: 0x0102030405060708, len: 0x0A0B0C0D }` into 12
     bytes and decode it.
  2. Read `BlobRef::EMPTY`.
  3. Add a `BlobRef` field to a derived struct in the WebAssembly package and
     build it.
- **Expected result:** `BlobRef::SIZE` is 12. The bytes are
  `08 07 06 05 04 03 02 01 0D 0C 0B 0A` and decode to the same value. `EMPTY`
  has offset 0 and length 0. The WebAssembly build succeeds.

### `BBT-SHAREREC-TC-008`

- **Preconditions:** A separate package.
- **Steps:**
  1. Compile
     `fn f<T: serialized_struct::SerializedStruct>() {} fn main() { f::<usize>(); }`.
- **Expected result:** Compilation fails with an error stating that the trait
  is not implemented for `usize`.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-SHAREREC-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SHAREREC-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SHAREREC-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SHAREREC-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SHAREREC-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SHAREREC-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SHAREREC-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SHAREREC-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Reading and writing blob values, and running the WebAssembly output in a
  browser.
