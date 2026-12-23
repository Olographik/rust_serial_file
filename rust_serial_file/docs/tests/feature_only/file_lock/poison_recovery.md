---
type: test
short_name: POISON
status: done
features:
  - ../../../features/single/file_lock.md
verified_commit: cb52a4e
---

# Recovery after a panic while writing

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** After a panic during a write, the lock reports errors
  until the caller has examined what changed.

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

A panic can leave a file half changed. The application must be told, and must
be able to decide what to do.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```rust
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileSnapshot { pub file_len: u64, pub element_count: u64, pub data_offset: u64 }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoisonReport {
    pub before: FileSnapshot,         // when the write guard was acquired
    pub after: Option<FileSnapshot>,  // when the panic dropped it
    pub thread_name: Option<String>,
}
// FileMetadata (file::file_metadata): element_count(&self) -> Result<u64>;
//   file_len(&self) -> Result<u64>; append_row(&mut self, &[u8]) -> Result<()>;
//   write_row(&mut self, index: u64, &[u8]) -> Result<()>;
//   read_row(&self, index: u64, &mut [u8]) -> Result<()>
// Result is anyhow::Result.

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
  ```
- **Data:** Given in each case. Each case uses its own temporary folder when it
  needs files. Unless stated otherwise, letters and digits given as file
  content or rows are ASCII bytes.
- **Cleanup:** Remove the package and the temporary folders.

## Test cases

| ID | Requirement IDs | Behavior verified |
|---|---|---|
| `BBT-POISON-TC-001` | `F-FLOCK-FR-012` | Every access is refused after a panic. |
| `BBT-POISON-TC-002` | `F-FLOCK-FR-013`, `F-FLOCK-FR-014` | The report describes the interrupted write. |
| `BBT-POISON-TC-003` | `F-FLOCK-FR-014` | A healthy lock has nothing to recover. |
| `BBT-POISON-TC-004` | `F-FLOCK-FR-015` | A panic is not counted as a finished session. |
| `BBT-POISON-TC-005` | `F-FLOCK-FR-012` | A panic while reading does not poison. |
| `BBT-POISON-TC-006` | `F-FLOCK-FR-013` | An unnamed thread is reported without a name. |
| `BBT-POISON-TC-007` | `F-FLOCK-FR-016` | An overwritten row is not detected. |

### `BBT-POISON-TC-001`

- **Preconditions:** A lock on a file with row size 4 holding 2 rows. A thread
  named `writer`, created with `std::thread::Builder`, takes a write guard,
  appends one row, and panics. It is joined.
- **Steps:**
  1. Call `read`, `write`, `try_read`, `try_write`, `get_mut`, and `into_inner`
     last.
- **Expected result:** Each call returns an error whose text contains
  `poisoned`. None panics.

### `BBT-POISON-TC-002`

- **Preconditions:** The poisoned lock of the first case, before `into_inner`.
- **Steps:**
  1. Call `recover()`, then `recover()` again.
  2. Take a read guard and read `element_count()`.
- **Expected result:** The first call returns `Some(report)` with `before` =
  length 8, count 2, offset 0; `after` = `Some` of length 12, count 3, offset
  0; and `thread_name` = `Some("writer")`. The second returns `None`. The read
  guard is obtained and the count is 3: nothing was repaired.

### `BBT-POISON-TC-003`

- **Preconditions:** A new lock.
- **Steps:**
  1. Take a write guard, append a row, drop it. Call `recover()`.
- **Expected result:** It returns `None` and the row is still present.

### `BBT-POISON-TC-004`

- **Preconditions:** A new lock.
- **Steps:**
  1. Take and drop a write guard. Panic in a thread that holds a write guard.
     Read `generation()` before `recover()`. Recover, take and drop a write
     guard, and read it again.
- **Expected result:** The values are 1 and 2.

### `BBT-POISON-TC-005`

- **Preconditions:** A lock with 1 row.
- **Steps:**
  1. Panic in a thread that holds a read guard, and join it. Call `write()`.
- **Expected result:** It returns a guard.

### `BBT-POISON-TC-006`

- **Preconditions:** A new lock.
- **Steps:**
  1. Panic in a thread created with `std::thread::spawn` that holds a write
     guard. Call `recover()`.
- **Expected result:** The report has `thread_name` equal to `None` and
  `before` equal to the content of `after`.

### `BBT-POISON-TC-007`

- **Preconditions:** A lock with 1 row.
- **Steps:**
  1. In a thread that then panics, take a write guard and replace row 0. Call
     `recover()`.
- **Expected result:** The report has `after == Some(before)`, although the row
  has changed. This is the documented limit.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-POISON-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-POISON-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-POISON-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-POISON-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-POISON-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-POISON-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-POISON-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Repairing the file, and errors that do not panic.
