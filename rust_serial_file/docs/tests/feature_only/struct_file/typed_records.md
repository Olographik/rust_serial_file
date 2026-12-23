---
type: test
short_name: TYPEDREC
status: done
features:
  - ../../../features/single/struct_file.md
verified_commit: cb52a4e
---

# Typed records in a file

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** Records are appended, inserted, replaced, removed,
  searched, and reread from a file with exact positions and bytes.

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

`StructFile` is the main type used by applications to store their records.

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
impl<T: SerializedStruct> StructFile<T> {
    pub fn open_or_create(path: impl AsRef<Path>, data_offset: u64) -> Result<Self>;
    pub fn into_file_metadata(self) -> FileMetadata;
    pub fn read_value_at(&self, index: usize) -> Result<T>;
    pub fn write_value_at(&mut self, index: usize, value: &T) -> Result<()>;
    pub fn write_multiple(&mut self, start: usize, values: &[T]) -> Result<()>; // start <= length
}
// SerialDataReader: serial_len(&self) -> usize; serial_is_empty(&self) -> bool;
//   serial_get(&self, index) -> Result<T>;
//   serial_iter(&self) -> Result<impl Iterator<Item = Result<T>>>;
//   serial_find_by<K>(&self, key: &K) -> Result<Option<usize>> where T: PartialOrd<K>
// SerialDataWriter (&mut self): serial_write(value); serial_insert(index, value);
//   serial_write_at(index, value); serial_remove(index); serial_remove_get(index) -> Result<T>;
//   serial_clear(); serial_truncate(len)
// SerialDataContainer (&mut self): serial_auto_insert(value) where T: PartialOrd<T>
// FileMetadata (file::file_metadata): open_or_create(path, element_size: u64, data_offset: u64)
//   -> Result<Self>; update_raw_metadata(&mut self, &[u8]) -> Result<()>
// Result is anyhow::Result. Without a prefix, record i takes SIZE bytes from i * SIZE.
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
| `BBT-TYPEDREC-TC-001` | `F-STRFILE-FR-003`, `F-STRFILE-FR-004`, `F-STRFILE-FR-005`, `F-STRFILE-DS-001`, `F-STRFILE-DS-002`, `F-STRFILE-LP-002`, `F-STRFILE-LP-003` | Records survive closing the file. |
| `BBT-TYPEDREC-TC-002` | `F-STRFILE-FR-006`, `F-STRFILE-FR-008`, `F-STRFILE-FR-009`, `F-STRFILE-DS-006`, `F-STRFILE-FR-012` | Inserting and removing keep the order. |
| `BBT-TYPEDREC-TC-003` | `F-STRFILE-FR-004`, `F-STRFILE-FR-006` | Replacing one record. |
| `BBT-TYPEDREC-TC-004` | `F-STRFILE-FR-013`, `F-STRFILE-DS-009` | A batch is written from the given position. |
| `BBT-TYPEDREC-TC-005` | `F-STRFILE-FR-013` | A batch that would leave a gap is refused. |
| `BBT-TYPEDREC-TC-006` | `F-STRFILE-FR-013` | Appending in batches equals one write. |
| `BBT-TYPEDREC-TC-007` | `F-STRFILE-FR-009` | Removing from a large file. |
| `BBT-TYPEDREC-TC-008` | `F-STRFILE-FR-010`, `F-STRFILE-DS-005` | Clearing and truncating keep the prefix. |
| `BBT-TYPEDREC-TC-009` | `F-STRFILE-FR-007`, `F-STRFILE-DS-007`, `F-STRFILE-DS-008` | Sorted insertion and search. |
| `BBT-TYPEDREC-TC-010` | `F-STRFILE-FR-002` | A row width that does not match is refused. |
| `BBT-TYPEDREC-TC-011` | `F-STRFILE-DS-004` | An incomplete record is not returned. |

### `BBT-TYPEDREC-TC-001`

- **Preconditions:** None.
- **Steps:**
  1. Open a missing path with `open_or_create(path, 0)`. Append
     `Rec { key: 1, value: 2 }` and `Rec { key: 3, value: 0x01020304 }`. Drop
     the file.
  2. Read the bytes with `std::fs::read`. Open the file again; read
     `serial_len`, `serial_get(0)`, `read_value_at(1)`, and collect
     `serial_iter`.
- **Expected result:** The bytes are
  `01 00 00 00 02 00 00 00 03 00 00 00 04 03 02 01`. The length is 2 and every
  read returns the appended records in order.

### `BBT-TYPEDREC-TC-002`

- **Preconditions:** A file with the keys 1, 2, 3 (value 0).
- **Steps:**
  1. Insert key 9 at index 1, key 8 at index 4, and key 7 at index 6.
  2. `serial_remove(0)`, `serial_remove_get(0)`, `serial_remove(3)`.
- **Expected result:** The first two insertions succeed and the keys are 1, 9,
  2, 3, 8. The third returns an error. The first removal succeeds, the second
  returns key 9, and the third returns an error. The keys are 2, 3, 8 and the
  file is 24 bytes long.

### `BBT-TYPEDREC-TC-003`

- **Preconditions:** A file with the keys 1, 2, 3.
- **Steps:**
  1. `write_value_at(1, ..)` with key 20, `serial_write_at(2, ..)` with key 30,
     and `write_value_at(3, ..)`.
- **Expected result:** The keys are 1, 20, 30. The last call returns an error.

### `BBT-TYPEDREC-TC-004`

- **Preconditions:** A file with the keys 1, 2, 3, 4.
- **Steps:**
  1. `write_multiple(1, keys 20, 30)`.
  2. `write_multiple(3, keys 40, 50, 60)`.
  3. `write_multiple(6, key 70)`.
  4. `write_multiple(7, [])`.
- **Expected result:** The keys are 1, 20, 30, 4; then 1, 20, 30, 40, 50, 60;
  then the same followed by 70. The last call succeeds and changes nothing. The
  length is 7.

### `BBT-TYPEDREC-TC-005`

- **Preconditions:** A file with 2 records.
- **Steps:**
  1. `write_multiple(3, one record)`, then `write_multiple(3, [])`.
- **Expected result:** Both return an error. The length is 2 and the file bytes
  are unchanged.

### `BBT-TYPEDREC-TC-006`

- **Preconditions:** Two missing paths; 2 500 records with keys 0 to 2 499.
- **Steps:**
  1. In the first file, for each batch of 1 000 records, call
     `write_multiple(file.serial_len(), batch)`.
  2. In the second file, call `write_multiple(0, all records)`.
- **Expected result:** The two files are identical and 20 000 bytes long.

### `BBT-TYPEDREC-TC-007`

- **Preconditions:** A file with 50 000 records with keys 0 to 49 999.
- **Steps:**
  1. `serial_remove_get(10)`, then insert key 10 again at index 10.
  2. Read keys 9, 10, 11, and 49 999 at the positions of the same number.
- **Expected result:** The removed key is 10. The length is 50 000 and every
  key equals its position.

### `BBT-TYPEDREC-TC-008`

- **Preconditions:** `FileMetadata::open_or_create(path, 8, 4)`, prefix set to
  `HEAD` with `update_raw_metadata`, dropped; then the file opened with
  `StructFile::<Rec>::open_or_create(path, 4)` and 3 records appended.
- **Steps:**
  1. `serial_truncate(5)`, `serial_truncate(1)`, and read the length after
     each. `serial_clear()`. Read the file.
- **Expected result:** The lengths are 3 and 1. The file finally contains
  exactly `HEAD`.

### `BBT-TYPEDREC-TC-009`

- **Preconditions:** The record type is `Rec` without the derived `PartialEq`.
  It implements by hand `PartialEq<Rec>`, `PartialOrd<Rec>`, `PartialEq<u32>`,
  and `PartialOrd<u32>`, all comparing `key` only. An empty file.
- **Steps:**
  1. `serial_auto_insert` the keys 5, 1, 9, then key 5 again with value 7.
  2. `serial_find_by(&5_u32)` and `serial_find_by(&6_u32)`.
- **Expected result:** The keys are 1, 5, 9 and the record with key 5 has value
  7. The searches return `Some(1)` and `None`.

### `BBT-TYPEDREC-TC-010`

- **Preconditions:** A `FileMetadata` opened with row size 7.
- **Steps:**
  1. `StructFile::<Rec, _>::new(metadata)`, where
     `new(metadata: M) -> Result<Self>`.
- **Expected result:** It returns an error.

### `BBT-TYPEDREC-TC-011`

- **Preconditions:** A file of 20 bytes: two records followed by 4 bytes.
- **Steps:**
  1. Open it with `open_or_create(path, 0)`; read the length, `serial_get(2)`,
     and the iterator.
- **Expected result:** The length is 2, the read returns an error, and the
  iterator yields two records.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-TYPEDREC-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-TYPEDREC-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-TYPEDREC-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-TYPEDREC-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-TYPEDREC-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-TYPEDREC-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-TYPEDREC-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-TYPEDREC-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-TYPEDREC-TC-009` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-TYPEDREC-TC-010` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-TYPEDREC-TC-011` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Views over borrowed or locked files, synchronization, and speed.
