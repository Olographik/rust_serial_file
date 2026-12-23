---
type: test
short_name: VIEWS
status: done
features:
  - ../../../features/single/struct_file.md
verified_commit: cb52a4e
---

# Views over borrowed files

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** Typed views over a borrowed file see each other's
  changes in turn, and read-only views cannot write.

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

Views let an application control who may write to a file, with the check done
by the compiler.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```rust
// Test record, 8 bytes: key then value, little-endian.
// use rust_serial_file::serialized_struct;
// use serialized_struct_derive::SerializedStruct;
#[derive(SerializedStruct, Debug, Clone, Copy, PartialEq)]
struct Rec { key: u32, value: u32 }

// rust_serial_file::file::struct_file; the traits of rust_serial_file::adapter
// give the serial_* methods and must be imported:
//   adapter::abstract_serial_read::SerialDataReader
//   adapter::abstract_serial_write::SerialDataWriter
//   adapter::abstract_data_container::SerialDataContainer
pub struct StructFile<T: SerializedStruct, M = FileMetadata>;
pub type StructReadOnlyFile<'a, T> = StructFile<T, &'a FileMetadata>;
pub type StructWriteFile<'a, T> = StructFile<T, &'a mut FileMetadata>;
impl<T: SerializedStruct, M: Borrow<FileMetadata>> StructFile<T, M> {
    pub fn new(metadata: M) -> Result<Self>;
    pub fn file_metadata(&self) -> &FileMetadata;
    pub fn into_inner(self) -> M;
    pub fn as_read_only(&self) -> StructReadOnlyFile<'_, T>;
}
// serial_write(&mut self, value: T) -> Result<()>, serial_len(&self) -> usize,
// serial_get(&self, index: usize) -> Result<T>
// FileMetadata (file::file_metadata): open_or_create(path, element_size: u64, data_offset: u64)
//   -> Result<Self>; element_count(&self) -> Result<u64>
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
| `BBT-VIEWS-TC-001` | `F-STRFILE-FR-001`, `F-STRFILE-FR-014` | Several read-only views agree. |
| `BBT-VIEWS-TC-002` | `F-STRFILE-FR-006`, `F-STRFILE-FR-015`, `F-STRFILE-DS-010` | A write view updates the borrowed file. |
| `BBT-VIEWS-TC-003` | `F-STRFILE-FR-006`, `F-STRFILE-FR-014` | A read-only view cannot write. |
| `BBT-VIEWS-TC-004` | `F-STRFILE-FR-016` | `as_read_only` gives the current content. |
| `BBT-VIEWS-TC-005` | `F-STRFILE-FR-001`, `F-STRFILE-FR-011` | The storage can be shared or recovered. |
| `BBT-VIEWS-TC-006` | `F-STRFILE-LP-009` | Views can be used from several threads. |
| `BBT-VIEWS-TC-007` | `F-STRFILE-LP-001` | Views are not cloneable. |

### `BBT-VIEWS-TC-001`

- **Preconditions:** A `FileMetadata` with row size 8 holding 3 records.
- **Steps:**
  1. Create two `StructReadOnlyFile::<Rec>` over `&metadata` and read all
     records through both, alternately.
- **Expected result:** Both have length 3 and return the same records.

### `BBT-VIEWS-TC-002`

- **Preconditions:** A new `FileMetadata` with row size 8.
- **Steps:**
  1. In a block, create a `StructWriteFile::<Rec>` over `&mut metadata` and
     append 2 records.
  2. Read `metadata.element_count()`, then create a read-only view and read its
     length.
- **Expected result:** Both are 2.

### `BBT-VIEWS-TC-003`

- **Preconditions:** A separate binary target.
- **Steps:**
  1. Compile a function that receives `view: &mut StructReadOnlyFile<'_, Rec>`
     and calls `view.serial_write(rec)`, with `SerialDataWriter` imported.
- **Expected result:** Compilation fails because the method is not available
  for this type. The same function with `StructWriteFile` compiles.

### `BBT-VIEWS-TC-004`

- **Preconditions:** An owned `StructFile<Rec>` with 2 records.
- **Steps:**
  1. Append a record, call `as_read_only()`, and read its length and last
     record.
  2. Drop the view and append another record.
- **Expected result:** The view has length 3 and returns the new record. The
  last append succeeds and the length is 4.

### `BBT-VIEWS-TC-005`

- **Preconditions:** A `FileMetadata` holding 2 records.
- **Steps:**
  1. Create `StructFile::<Rec, _>::new(Arc::new(metadata))`; read a record;
     call `into_inner()`.
  2. Recover the `FileMetadata` with `Arc::into_inner` and create an owned
     `StructFile::<Rec>` from it; append a record; call
     `file_metadata().element_count()`.
- **Expected result:** It compiles, the read returns the record, and the final
  count is 3.

### `BBT-VIEWS-TC-006`

- **Preconditions:** A `FileMetadata` holding 1 000 records whose key is their
  position.
- **Steps:**
  1. Create one `StructReadOnlyFile` and share it between 4 threads with
     `std::thread::scope`; each reads all records with `serial_get`.
- **Expected result:** It compiles and every key equals its position.

### `BBT-VIEWS-TC-007`

- **Preconditions:** A separate binary target.
- **Steps:**
  1. Compile `fn f<T: Clone>() {}` called with `StructFile<Rec>`, then with
     `StructReadOnlyFile<'static, Rec>`.
- **Expected result:** Both compilations fail because `Clone` is not
  implemented.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-VIEWS-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-VIEWS-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-VIEWS-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-VIEWS-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-VIEWS-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-VIEWS-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-VIEWS-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Compiler errors showed the runner the public declaration of `StructFile`; it
  opened no source file.
- Failed cases: none.

## Out of scope

- The operations on records themselves, and views held by locks.
