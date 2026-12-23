---
type: test
short_name: SYNCOPEN
status: done
features:
  - ../../../features/single/file_sync.md
verified_commit: cb52a4e
---

# Synchronizing and reopening

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.2
- **Short description:** After a synchronization, the file on disk holds
  exactly the rows the program sees, at every layer.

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

Applications use a synchronization as a commit point. What it leaves on disk
must reopen as expected.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|
| 0.2 | 2026-12-23 | `Olographik` | Added missing method signatures to the Interface under test, after the first run. No case changed. |

## Interface under test

```rust
// Test record, 8 bytes: key then value, little-endian.
// use rust_serial_file::serialized_struct;
// use serialized_struct_derive::SerializedStruct;
#[derive(SerializedStruct, Debug, Clone, Copy, PartialEq)]
struct Rec { key: u32, value: u32 }

// Every method below returns anyhow::Result<()>.
// FileMetadata (file::file_metadata), &mut self:      sync_data(), sync_all()
// BufferedWriter (file::buffered_writer), &mut self:  sync_data(), sync_all()   flush first
// StructFile, writable (file::struct_file), &mut self: sync_data(), sync_all()
// FileLock (file::file_lock), &self:                  sync_data(), sync_all()   takes the write lock
// FileAtlas<K> (file::file_atlas), &self:             sync(&key), sync_all_files()
pub struct FileAtlasSyncError<K> { pub failures: Vec<(K, anyhow::Error)> }  // file::file_atlas
// Returned inside anyhow::Error by sync_all_files: downcast_ref::<FileAtlasSyncError<K>>().

// Used by the steps:
// FileMetadata::open_or_create(path, element_size: u64, data_offset: u64) -> Result<Self>;
//   append_row(&mut self, &[u8]); reserve_rows(&mut self, count: u64); element_count(&self) -> Result<u64>
// BufferedWriter::with_capacity(&mut FileMetadata, rows: usize) -> Result<Self>;
//   write_row(&mut self, index: u64, &[u8]); an index equal to the number of rows appends
// StructFile::<T>::open_or_create(path, data_offset: u64) -> Result<Self>;
//   serial_write(value), serial_len() -> usize  (traits adapter::abstract_serial_write::SerialDataWriter
//   and adapter::abstract_serial_read::SerialDataReader)
// StructReadOnlyFile<'a, T> = StructFile<T, &'a FileMetadata>
// FileLock::open_or_create(path, element_size, data_offset) -> Result<Self>; write(&self) -> Result<guard>
// FileAtlas::<K>::new(); open_or_create(&self, key, path, element_size, data_offset);
//   with_write(&self, &key, |file: &mut FileMetadata| -> Result<R>)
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
| `BBT-SYNCOPEN-TC-001` | `F-FSYNC-FR-001`, `F-FSYNC-FR-003`, `F-FSYNC-DS-001`, `F-FSYNC-DS-002` | Reserved rows are released. |
| `BBT-SYNCOPEN-TC-002` | `F-FSYNC-FR-002`, `F-FSYNC-FR-008` | Synchronizing again changes nothing. |
| `BBT-SYNCOPEN-TC-003` | `F-FSYNC-FR-003` | A length changed by another handle is respected. |
| `BBT-SYNCOPEN-TC-004` | `F-FSYNC-FR-004` | Buffered rows are written, then synchronized. |
| `BBT-SYNCOPEN-TC-005` | `F-FSYNC-FR-004`, `F-FSYNC-LP-002` | A failed flush is reported and keeps the rows. |
| `BBT-SYNCOPEN-TC-006` | `F-FSYNC-FR-005` | Typed files synchronize, read-only views do not. |
| `BBT-SYNCOPEN-TC-007` | `F-FSYNC-FR-006`, `F-FSYNC-LP-001` | A lock synchronizes when it is free. |
| `BBT-SYNCOPEN-TC-008` | `F-FSYNC-FR-007` | The atlas synchronizes one or all files. |
| `BBT-SYNCOPEN-TC-009` | `F-FSYNC-FR-007`, `F-FSYNC-LP-003` | A failure does not stop the others. |

### `BBT-SYNCOPEN-TC-001`

- **Preconditions:** A new file, row size 4, prefix 0, with the rows `aaaa`,
  `bbbb`, `cccc` and `reserve_rows(100)`.
- **Steps:**
  1. Read the length on disk. Call `sync_data()`. Read the length and the
     bytes.
  2. Open the path again and read `element_count()`.
  3. Append `dddd` with the first object, call `sync_all()`, and read the
     bytes.
- **Expected result:** The length is 400, then 12, and the bytes are
  `aaaabbbbcccc`. The second object counts 3 rows. The final bytes are
  `aaaabbbbccccdddd`.

### `BBT-SYNCOPEN-TC-002`

- **Preconditions:** The file of the first case after its last step.
- **Steps:**
  1. Call `sync_data()` twice and `sync_all()` twice.
- **Expected result:** Every call succeeds and the bytes are the same.

### `BBT-SYNCOPEN-TC-003`

- **Preconditions:** A new file, row size 2, with one row and
  `reserve_rows(4)`.
- **Steps:**
  1. Set the length to 4 bytes with another `std::fs::File` and `set_len`. Call
     `sync_data()`. Read the length.
- **Expected result:** It succeeds and the length is 4.

### `BBT-SYNCOPEN-TC-004`

- **Preconditions:** An empty file, row size 2, and a `BufferedWriter` of
  capacity 10.
- **Steps:**
  1. Append `aa` and `bb`. Read the file. Call `sync_data()`. Read the file
     while the writer is alive.
- **Expected result:** The file is empty, then `aabb`.

### `BBT-SYNCOPEN-TC-005`

- **Preconditions:** A file containing `abcdefgh`, row size 2, and a writer of
  capacity 3 with `write_row(2, "XY")` pending.
- **Steps:**
  1. Shorten the file to 2 bytes with another handle; call `sync_data()`.
  2. Write `abcdefgh` back with another handle, without replacing the file;
     call `sync_data()`.
- **Expected result:** The first call returns an error. The second succeeds and
  the file is `abcdXYgh`.

### `BBT-SYNCOPEN-TC-006`

- **Preconditions:** A new `StructFile::<Rec>`, and a separate binary target.
- **Steps:**
  1. Append 2 records and call `sync_data()`, then `sync_all()`. Open the path
     again and read the length.
  2. Compile a function that receives `view: &mut StructReadOnlyFile<'_, Rec>`
     and calls `view.sync_data()`.
- **Expected result:** The length is 2. The compilation fails because the
  method is not available.

### `BBT-SYNCOPEN-TC-007`

- **Preconditions:** A `FileLock` with row size 4, one row, and
  `reserve_rows(10)`.
- **Steps:**
  1. Call `sync_data()` and read the length on disk.
  2. Panic in a thread that holds a write guard, and join it. Call
     `sync_data()` and `sync_all()`.
- **Expected result:** The length is 4. The last two calls return an error
  containing `poisoned`.

### `BBT-SYNCOPEN-TC-008`

- **Preconditions:** An atlas with keys `a`, `b`, `c` (type `String`), row size
  4, each with one row and `reserve_rows(8)`.
- **Steps:**
  1. `sync("a")`; read the three lengths. `sync("z")`.
  2. `sync_all_files()`; read the three lengths.
- **Expected result:** The lengths are 4, 32, 32. The unknown key returns an
  error. At the end the lengths are 4, 4, 4.

### `BBT-SYNCOPEN-TC-009`

- **Preconditions:** The atlas of the previous case with `reserve_rows(8)`
  called again on `a` and `c`. A thread has panicked inside
  `with_write("b", ..)`.
- **Steps:**
  1. Call `sync_all_files()`. Read the lengths of `a` and `c`.
- **Expected result:** It returns an error that downcasts to
  `FileAtlasSyncError<String>` with exactly one failure, whose key is `b`. The
  text of the error contains `b` and `poisoned`. The two lengths are 4.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-SYNCOPEN-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SYNCOPEN-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SYNCOPEN-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SYNCOPEN-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SYNCOPEN-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SYNCOPEN-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SYNCOPEN-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SYNCOPEN-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-SYNCOPEN-TC-009` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Whether the data survives a power failure, which a test cannot observe.
