---
type: test
short_name: COMPACT
status: done
features:
  - ../../../features/single/dynamic_storage.md
verified_commit: cb52a4e
---

# Paired files and compaction

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.2
- **Short description:** A struct file and its blob file are used together, and
  compaction removes the holes while every record keeps its value.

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

Compaction rewrites both files. A mistake or an interruption must not lose data
or leave a record pointing to another value.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|
| 0.2 | 2026-12-23 | `Olographik` | Added missing method signatures to the Interface under test, after the first run. No case changed. |

## Interface under test

```rust
// Test record, 20 bytes. use rust_serial_file::serialized_struct;
#[derive(serialized_struct_derive::SerializedStruct, Debug, Clone, Copy, PartialEq)]
struct Named { time: u64, name: BlobRef }
impl BlobFields for Named {
    fn blob_refs_mut(&mut self, f: &mut dyn FnMut(&mut BlobRef)) { f(&mut self.name) }
}

// rust_serial_file::file::blob_file
pub struct BlobRef { pub offset: u64, pub len: u32 }      // BlobRef::EMPTY = offset 0, len 0
#[derive(Debug, PartialEq)]
pub struct BlobStats {
    pub file_len: u64, pub live_blocks: usize, pub live_bytes: u64,  // live_bytes: capacities
    pub free_blocks: usize, pub free_bytes: u64,                     // free_bytes: headers included
    pub largest_free_block: u32,                                     // capacity
}
impl BlobFile {
    pub fn open_or_create(path: impl AsRef<Path>) -> Result<Self>;
    pub fn write(&mut self, bytes: &[u8]) -> Result<BlobRef>;
    pub fn write_str(&mut self, s: &str) -> Result<BlobRef>;
    pub fn read(&self, r: BlobRef) -> Result<Vec<u8>>;
    pub fn read_into(&self, r: BlobRef, buf: &mut [u8]) -> Result<()>;  // exact length
    pub fn read_string(&self, r: BlobRef) -> Result<String>;
    pub fn update(&mut self, r: BlobRef, bytes: &[u8]) -> Result<BlobRef>;
    pub fn free(&mut self, r: BlobRef) -> Result<()>;
    pub fn stats(&self) -> BlobStats;
}
pub trait BlobFields { fn blob_refs_mut(&mut self, f: &mut dyn FnMut(&mut BlobRef)); }

// rust_serial_file::file::struct_blob_file
impl<T: SerializedStruct> StructBlobFile<T> {
    pub fn open_or_create(path: impl AsRef<Path>, blob_path: impl AsRef<Path>, data_offset: u64) -> Result<Self>;
    pub fn blob(&self) -> &BlobFile;
    pub fn parts(&self) -> Result<(StructReadOnlyFile<'_, T>, &BlobFile)>;
    pub fn parts_mut(&mut self) -> Result<(StructWriteFile<'_, T>, &mut BlobFile)>;
    pub fn sync_data(&mut self) -> Result<()>;
    pub fn sync_all(&mut self) -> Result<()>;
    pub fn into_parts(self) -> (FileMetadata, BlobFile);
    pub fn compact(&mut self) -> Result<BlobStats>;           // T: BlobFields
}
// Rows: serial_write(value), serial_write_at(index, value), serial_get(index),
//   serial_len() -> usize from the traits adapter::abstract_serial_write::SerialDataWriter
//   and adapter::abstract_serial_read::SerialDataReader
// FileMetadata (file::file_metadata): update_raw_metadata(&mut self, &[u8]) -> Result<()>

// rust_serial_file::file::file_atlas, FileAtlas<K>
//   new(); open_struct::<T>(key, path, data_offset) -> Result<Arc<FileLock>>
//   open_struct_with_blob::<T>(key, path, blob_path, data_offset) -> Result<Arc<FileLock>>
//   with_struct_blob_read::<T, _, _>(&key, |rows: &StructReadOnlyFile<T>, blob: &BlobFile| -> Result<R>)
//   with_struct_blob_write::<T, _, _>(&key, |rows: &mut StructWriteFile<T>, blob: &mut BlobFile| -> Result<R>)
//   compact_blob::<T, _>(&key) -> Result<BlobStats>
// FileAtlasError::FileLocked is found with error.downcast_ref::<FileAtlasError>().
//
// Compaction writes `<path>.compact` for both files, then renames them over the
// originals. Result is anyhow::Result.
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
| `BBT-COMPACT-TC-001` | `F-DYNSTO-FR-010` | Records and values are used together. |
| `BBT-COMPACT-TC-002` | `F-DYNSTO-FR-007`, `F-DYNSTO-FR-008`, `F-DYNSTO-DS-004` | Compaction removes holes and unused values. |
| `BBT-COMPACT-TC-003` | `F-DYNSTO-FR-008` | Each reference gets its own copy. |
| `BBT-COMPACT-TC-004` | `F-DYNSTO-FR-008` | The prefix is kept. |
| `BBT-COMPACT-TC-005` | `F-DYNSTO-FR-016` | A failed compaction changes nothing. |
| `BBT-COMPACT-TC-006` | `F-DYNSTO-FR-009`, `F-DYNSTO-FR-016` | An interrupted compaction is reported. |
| `BBT-COMPACT-TC-007` | `F-DYNSTO-FR-016` | A failed replacement explains the state. |
| `BBT-COMPACT-TC-008` | `F-DYNSTO-FR-011`, `F-DYNSTO-FR-012` | The atlas owns both files. |
| `BBT-COMPACT-TC-009` | `F-DYNSTO-FR-012` | An entry without a blob file is an error. |
| `BBT-COMPACT-TC-010` | `F-DYNSTO-FR-010`, `F-DYNSTO-FR-015` | Files remember their path. |

### `BBT-COMPACT-TC-001`

- **Preconditions:** `rows.bin` and `rows.blob` in a temporary directory,
  prefix 0.
- **Steps:**
  1. Append 3 records whose names are `n0`, `n1`, and a string of 1 000 `z`,
     using `parts_mut`. Call `sync_data()` and `sync_all()`. Drop the object,
     open it again, and read every name with `parts`.
- **Expected result:** The three names are equal. `rows.bin` is 60 bytes long.

### `BBT-COMPACT-TC-002`

- **Preconditions:** 6 records with the names `n0` to `n5`. The names of
  records 1 and 3 are updated to strings of 20 letters and the records
  rewritten with the returned references. A value of 12 bytes is written that
  no record references.
- **Steps:**
  1. Read the statistics. Call `compact()`. Read every name and every
     reference. List the directory.
  2. Append a record with the name `new`. Drop the object, open it again, and
     read every name.
- **Expected result:** Before, there are 2 free blocks. The returned statistics
  have 6 live blocks, `live_bytes` 80, no free block, and `file_len` 144. The
  names are unchanged and the offsets of the references are 24, 40, 72, 88,
  120, and 136. The directory contains only the two files. After reopening, the
  7 names are correct.

### `BBT-COMPACT-TC-003`

- **Preconditions:** 2 records that hold the same `BlobRef`.
- **Steps:**
  1. Call `compact()` and read both records.
- **Expected result:** There are 2 live blocks. The offsets differ and both
  names equal the original.

### `BBT-COMPACT-TC-004`

- **Preconditions:** A pair opened with prefix 4 and one record; `into_parts`,
  prefix set to `HEAD` with `update_raw_metadata`, both parts dropped, and the
  pair opened again.
- **Steps:**
  1. Call `compact()`, drop the object, and read the first 4 bytes of the
     struct file. Open it again and read the record.
- **Expected result:** The bytes are `HEAD` and the name is unchanged.

### `BBT-COMPACT-TC-005`

- **Preconditions:** A pair with one valid record and one record holding
  `BlobRef { offset: 4096, len: 3 }`.
- **Steps:**
  1. Read the bytes of both files. Call `compact()`. Read the bytes again and
     list the directory. Read the first name.
- **Expected result:** It returns an error. The bytes are identical, the
  directory contains only the two files, and the name is read correctly.

### `BBT-COMPACT-TC-006`

- **Preconditions:** A pair with one record, kept open.
- **Steps:**
  1. Create an empty `rows.bin.compact`. Open the pair with a second object;
     call `compact()` on the first. Remove the file.
  2. Do the same with `rows.blob.compact`.
- **Expected result:** Every call returns an error, and the error of each
  opening names the `.compact` file. The record is still readable at the end.

### `BBT-COMPACT-TC-007`

- **Preconditions:** Linux only. A pair with one record, kept open.
- **Steps:**
  1. Delete `rows.bin` and create a directory `rows.bin` that contains a file.
     Call `compact()`. List the directory.
- **Expected result:** It returns an error that says what to do with the
  `.compact` files. Both `rows.bin.compact` and `rows.blob.compact` exist, and
  `rows.blob` still exists.

### `BBT-COMPACT-TC-008`

- **Preconditions:** `FileAtlas::<String>`, with key `n` opened by
  `open_struct_with_blob::<Named>`.
- **Steps:**
  1. Append 4 named records in one `with_struct_blob_write`, update the first
     to a longer name, and read all with `with_struct_blob_read`.
  2. In a second atlas, open the same struct file with a new blob path, then a
     new struct path with the same blob file.
  3. Call `compact_blob::<Named, _>("n")`. Repeat the two openings of the
     previous step and read all names.
- **Expected result:** The names are correct before and after. Every opening by
  the second atlas returns `FileLocked`. The compaction returns no free block.

### `BBT-COMPACT-TC-009`

- **Preconditions:** An atlas with key `p` opened by `open_struct::<Named>`.
- **Steps:**
  1. Call `with_struct_blob_read`, `with_struct_blob_write`, and `compact_blob`
     on `p`, with closures that set a flag.
- **Expected result:** The three calls return an error and the flag is not set.

### `BBT-COMPACT-TC-010`

- **Preconditions:** A pair with no record.
- **Steps:**
  1. Call `into_parts()` and read `path()` on the `FileMetadata` and on the
     `BlobFile`; both have the signature `path(&self) -> Option<&Path>`.
- **Expected result:** They are the two paths given at opening.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-COMPACT-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-COMPACT-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-COMPACT-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-COMPACT-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-COMPACT-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-COMPACT-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-COMPACT-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-COMPACT-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-COMPACT-TC-009` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-COMPACT-TC-010` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Recovering by hand after an interrupted compaction, and the behavior on
  Windows of the case limited to Linux.
