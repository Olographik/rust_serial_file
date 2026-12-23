---
type: test
short_name: THRLOCK
status: done
features:
  - ../../../features/single/file_lock.md
verified_commit: cb52a4e
---

# Coordinating threads on one file

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.2
- **Short description:** Many threads can read one file, or one thread can
  write it, and views and buffers keep the lock while they live.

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

Without this guarantee, a reader could see a half-written row.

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

// rust_serial_file::file::file_lock
impl FileLock {
    pub fn new(metadata: FileMetadata) -> Self;
    pub fn open_or_create(path: impl AsRef<Path>, element_size: u64, data_offset: u64) -> Result<Self>;
    pub fn read(&self) -> Result<FileReadGuard<'_>>;               // blocks while written
    pub fn write(&self) -> Result<FileWriteGuard<'_>>;             // blocks while used
    pub fn try_read(&self) -> Result<Option<FileReadGuard<'_>>>;   // None when busy
    pub fn try_write(&self) -> Result<Option<FileWriteGuard<'_>>>; // None when busy
    pub fn get_mut(&mut self) -> Result<&mut FileMetadata>;
    pub fn into_inner(self) -> Result<FileMetadata>;
    pub fn generation(&self) -> u64;
    pub fn recover(&self) -> Result<Option<PoisonReport>>;
}
// Guards dereference to FileMetadata; only the write guard gives &mut access.
// FileMetadata (file::file_metadata):
//   open_or_create(path, element_size: u64, data_offset: u64) -> Result<Self>;
//   element_count(&self) -> Result<u64>;
//   file_len(&self) -> Result<u64>; append_row(&mut self, &[u8]) -> Result<()>;
//   write_row(&mut self, index: u64, &[u8]) -> Result<()>;
//   read_row(&self, index: u64, &mut [u8]) -> Result<()>
// Result is anyhow::Result.
// BufferedWriter::with_capacity(&mut FileMetadata, rows: usize) -> Result<Self>;
//   write_row(&mut self, index: u64, &[u8]) -> Result<()>   (file::buffered_writer);
//   an index equal to the number of rows appends
// StructFile::<T, M>::new(metadata: M) -> Result<Self>      (file::struct_file)
//   accepts a guard. serial_write(&mut self, value: T) -> Result<()>,
//   serial_get(&self, index: usize) -> Result<T> and
//   serial_len(&self) -> usize come from the traits
//   adapter::abstract_serial_write::SerialDataWriter and
//   adapter::abstract_serial_read::SerialDataReader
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
| `BBT-THRLOCK-TC-001` | `F-FLOCK-FR-003`, `F-FLOCK-FR-004`, `F-FLOCK-FR-008` | Readers share, a writer excludes. |
| `BBT-THRLOCK-TC-002` | `F-FLOCK-FR-004`, `F-FLOCK-FR-007` | A waiting writer proceeds when the readers leave. |
| `BBT-THRLOCK-TC-003` | `F-FLOCK-FR-005`, `F-FLOCK-FR-006`, `F-FLOCK-FR-009` | Written rows are visible to the next guard. |
| `BBT-THRLOCK-TC-004` | `F-FLOCK-FR-015` | The generation counts finished write sessions. |
| `BBT-THRLOCK-TC-005` | `F-FLOCK-FR-001`, `F-FLOCK-FR-010`, `F-FLOCK-FR-011`, `F-FLOCK-DS-001` | Exclusive access needs no guard. |
| `BBT-THRLOCK-TC-006` | `F-FLOCK-FR-002` | Constructor errors are forwarded. |
| `BBT-THRLOCK-TC-007` | `F-FLOCK-FR-020`, `F-FLOCK-FR-021`, `F-FLOCK-FR-022`, `F-FLOCK-LP-004` | A typed view holds the lock. |
| `BBT-THRLOCK-TC-008` | `F-FLOCK-FR-018`, `F-FLOCK-FR-019` | Buffered rows are written before the lock is released. |
| `BBT-THRLOCK-TC-009` | `F-FLOCK-LP-001` | The lock can be shared between threads. |
| `BBT-THRLOCK-TC-010` | `F-FLOCK-FR-017`, `F-FLOCK-LP-004` | Several buffered readers work under read locks. |
| `BBT-THRLOCK-TC-011` | `F-FLOCK-LP-002` | A guard cannot outlive its lock. |

### `BBT-THRLOCK-TC-001`

- **Preconditions:** `FileLock::open_or_create(path, 4, 0)` in a temporary
  directory.
- **Steps:**
  1. Hold two read guards. Call `try_read` and `try_write`.
  2. Drop them. Hold a write guard. From another thread, call `try_read` and
     `try_write`.
  3. Drop it and call `try_write`.
- **Expected result:** With readers, `try_read` returns `Some` and `try_write`
  returns `None`. With the writer, both return `None`. At the end `try_write`
  returns `Some`. No call returns an error.

### `BBT-THRLOCK-TC-002`

- **Preconditions:** The same lock, in an `Arc`.
- **Steps:**
  1. Hold a read guard. Start a thread that calls `write()` and then sends a
     message on a channel. Wait 200 ms for the message.
  2. Drop the read guard and wait up to 5 s.
- **Expected result:** No message arrives during the first wait. It arrives
  during the second.

### `BBT-THRLOCK-TC-003`

- **Preconditions:** The same lock, in an `Arc`.
- **Steps:**
  1. Start 4 threads; each takes a write guard 25 times and appends one row of
     4 bytes holding a number unique to the thread and iteration.
  2. Join them, take a read guard, and read all rows.
- **Expected result:** The count is 100 and each number occurs exactly once.

### `BBT-THRLOCK-TC-004`

- **Preconditions:** A new lock.
- **Steps:**
  1. Read `generation()`. Take and drop a read guard, then a write guard twice.
     Read it again. Hold a write guard obtained with `try_write`, drop it, and
     read it again.
- **Expected result:** The values are 0, 2, and 3.

### `BBT-THRLOCK-TC-005`

- **Preconditions:** A `FileMetadata` opened with row size 4, given to
  `FileLock::new`.
- **Steps:**
  1. Append a row through `get_mut()`, then call `into_inner()` and read
     `element_count()`.
  2. List the files of the directory.
- **Expected result:** The count is 1. The directory contains only the data
  file.

### `BBT-THRLOCK-TC-006`

- **Preconditions:** None.
- **Steps:**
  1. `FileLock::open_or_create(path, 0, 0)`.
- **Expected result:** It returns an error.

### `BBT-THRLOCK-TC-007`

- **Preconditions:** `FileLock::open_or_create(path, 8, 0)`.
- **Steps:**
  1. Create `StructFile::<Rec, _>::new(lock.write()?)?`, append a record, and
     call `lock.try_read()` while the view lives.
  2. Drop the view. Create one from `lock.read()?`, read the record, and call
     `lock.try_write()` and `lock.try_read()`.
  3. Drop the view and call `lock.try_write()`.
- **Expected result:** During the first view, `try_read` returns `None`. During
  the second, the record is read, `try_write` returns `None`, and `try_read`
  returns `Some`. At the end `try_write` returns `Some`.

### `BBT-THRLOCK-TC-008`

- **Preconditions:** `FileLock::open_or_create(path, 4, 0)`.
- **Steps:**
  1. In a block, take a write guard, create a `BufferedWriter` of capacity 10
     over it, and append 3 rows without flushing.
  2. Take a read guard and read `element_count()`.
- **Expected result:** The count is 3.

### `BBT-THRLOCK-TC-009`

- **Preconditions:** A separate binary target.
- **Steps:**
  1. Compile `fn f<T: Send + Sync>() {}` called with `FileLock`.
- **Expected result:** It compiles.

### `BBT-THRLOCK-TC-010`

- **Preconditions:** `FileLock::open_or_create(path, 8, 0)` holding 1 000 rows,
  where row `i` is `i` as a little-endian `u64`.
- **Steps:**
  1. In 4 threads that wait for each other with a `std::sync::Barrier` after
     taking their guard, create `BufferedReader::new(&guard)?`
     (`file::buffered_reader`) and read every row with
     `read_row(&mut self, index: u64) -> Result<&[u8]>`.
  2. In one more read guard, count the items of `guard.rows()?`.
- **Expected result:** All threads pass the barrier within 5 s and every row
  holds its index. The count is 1 000.

### `BBT-THRLOCK-TC-011`

- **Preconditions:** A separate binary target.
- **Steps:**
  1. Compile a function that creates a `FileLock` and returns `lock.read()`
     with the type `FileReadGuard<'static>`.
- **Expected result:** Compilation fails with a lifetime or borrow error.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-THRLOCK-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-THRLOCK-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-THRLOCK-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-THRLOCK-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-THRLOCK-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-THRLOCK-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-THRLOCK-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-THRLOCK-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-THRLOCK-TC-009` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-THRLOCK-TC-010` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-THRLOCK-TC-011` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Compiler errors showed the runner the public signature of `serial_write`; it
  opened no source file.
- Failed cases: none.

## Out of scope

- Panics while writing, access by other processes, and the fairness between
  waiting threads.
