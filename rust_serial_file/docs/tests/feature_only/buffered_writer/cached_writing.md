---
type: test
short_name: CACHEWR
status: done
features:
  - ../../../features/single/buffered_writer.md
verified_commit: cb52a4e
---

# Cached row writing

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** Rows written through a buffered writer reach the file
  exactly once, whatever the cache size, on flush, when full, and on drop.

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

Users must not lose or duplicate rows because of the cache, and must see the
errors of an explicit flush.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```rust
// rust_serial_file::file::file_metadata
impl FileMetadata {
    pub fn open_or_create(path: impl AsRef<Path>, element_size: u64, data_offset: u64) -> Result<Self>;
}
// rust_serial_file::file::buffered_writer
impl<'a> BufferedWriter<'a> {
    pub fn new(metadata: &'a mut FileMetadata) -> Result<Self>;          // cache of about 64 KiB
    pub fn with_capacity(metadata: &'a mut FileMetadata, row_capacity: usize) -> Result<Self>;
    pub fn write_row(&mut self, index: u64, row: &[u8]) -> Result<()>;   // index <= len()
    pub fn write_rows(&mut self, start: u64, rows: &[u8]) -> Result<()>; // start <= len()
    pub fn flush(&mut self) -> Result<()>;
    pub fn len(&self) -> u64;          // includes rows accepted but not flushed
    pub fn is_empty(&self) -> bool;
}
// Dropping the writer flushes it; errors are then lost. Result is anyhow::Result.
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
| `BBT-CACHEWR-TC-001` | `F-BUFWR-FR-002`, `F-BUFWR-FR-005`, `F-BUFWR-FR-008`, `F-BUFWR-DS-002` | Rows stay in the cache until flushed. |
| `BBT-CACHEWR-TC-002` | `F-BUFWR-FR-005`, `F-BUFWR-DS-004` | A full cache is flushed. |
| `BBT-CACHEWR-TC-003` | `F-BUFWR-FR-005`, `F-BUFWR-LP-007` | Dropping the writer flushes it. |
| `BBT-CACHEWR-TC-004` | `F-BUFWR-FR-004`, `F-BUFWR-DS-004` | A write elsewhere does not disturb other rows. |
| `BBT-CACHEWR-TC-005` | `F-BUFWR-FR-003`, `F-BUFWR-FR-007`, `F-BUFWR-FR-010`, `F-BUFWR-FR-011` | A block can replace and append. |
| `BBT-CACHEWR-TC-006` | `F-BUFWR-FR-006`, `F-BUFWR-DS-005` | A block larger than the cache. |
| `BBT-CACHEWR-TC-007` | `F-BUFWR-LP-004`, `F-BUFWR-LP-005`, `F-BUFWR-LP-006`, `F-BUFWR-DS-003` | Invalid writes are refused. |
| `BBT-CACHEWR-TC-008` | `F-BUFWR-LP-003` | A zero capacity is refused. |
| `BBT-CACHEWR-TC-009` | `F-BUFWR-FR-008`, `F-BUFWR-LP-002` | A failed flush keeps the rows for a retry. |
| `BBT-CACHEWR-TC-010` | `F-BUFWR-FR-001`, `F-BUFWR-FR-009`, `F-BUFWR-DS-001` | The result does not depend on the cache size. |

### `BBT-CACHEWR-TC-001`

- **Preconditions:** A file containing `aabb`, row size 2, prefix 0; a writer
  of capacity 4.
- **Steps:**
  1. `write_row(1, "XX")`, then `write_row(2, "cc")`. Read `len()` and the file
     with `std::fs::read`.
  2. `flush()`; read the file. `flush()` again.
- **Expected result:** After the first step `len()` is 3 and the file is still
  `aabb`. After the flush it is `aaXXcc`. The second flush succeeds and changes
  nothing.

### `BBT-CACHEWR-TC-002`

- **Preconditions:** An empty file, row size 2; a writer of capacity 2.
- **Steps:**
  1. Append `aa`; read the file. Append `bb`; read the file.
- **Expected result:** The file is empty, then `aabb`.

### `BBT-CACHEWR-TC-003`

- **Preconditions:** An empty file, row size 2; a writer of capacity 10.
- **Steps:**
  1. Append `aa` and `bb`, then drop the writer. Read the file.
- **Expected result:** The file is `aabb`.

### `BBT-CACHEWR-TC-004`

- **Preconditions:** A file containing `aabbccddee`, row size 2; a writer of
  capacity 3.
- **Steps:**
  1. `write_row(4, "44")`, `write_row(0, "00")`, then `flush()`.
- **Expected result:** The file is `00bbccdd44`.

### `BBT-CACHEWR-TC-005`

- **Preconditions:** A file containing `aabb`, row size 2; a writer of capacity
  5.
- **Steps:**
  1. `write_rows(1, "112233")`, then `flush()`.
- **Expected result:** `len()` is 4 and the file is `aa112233`.

### `BBT-CACHEWR-TC-006`

- **Preconditions:** A file containing `aabb`, row size 2; a writer of capacity
  2.
- **Steps:**
  1. `write_row(0, "00")`, then `write_rows(1, "11223344")`. Read the file
     before any flush.
- **Expected result:** The file is `0011223344` and `len()` is 5.

### `BBT-CACHEWR-TC-007`

- **Preconditions:** A file containing `aabb`, row size 2; a writer of capacity
  4.
- **Steps:**
  1. `write_row(3, "xx")`, `write_row(0, "x")`, `write_rows(0, "xxx")`,
     `write_rows(3, "xx")`, `write_rows(3, "")`, and `write_rows(2, "")`.
  2. `flush()`; read the file.
- **Expected result:** The first five return an error and the last succeeds.
  `len()` is 2 and the file is `aabb`.

### `BBT-CACHEWR-TC-008`

- **Preconditions:** Any file.
- **Steps:**
  1. `with_capacity(.., 0)`.
- **Expected result:** It returns an error.

### `BBT-CACHEWR-TC-009`

- **Preconditions:** A file containing `abcdefgh`, row size 2; a writer of
  capacity 3.
- **Steps:**
  1. `write_row(2, "XY")`.
  2. Shorten the file to 2 bytes with another handle and `set_len`; call
     `flush()`.
  3. Write `abcdefgh` back into the same file with another handle, without
     replacing the file; call `flush()`.
- **Expected result:** The first flush returns an error. The second succeeds
  and the file is `abcdXYgh`.

### `BBT-CACHEWR-TC-010`

- **Preconditions:** Empty files, row size 2.
- **Steps:**
  1. For the default cache and for capacities 1, 3, and 1 000: append 500 rows
     holding their index as a little-endian `u16`, replace every tenth row with
     `FF FF`, and drop the writer.
- **Expected result:** The files are identical: 1 000 bytes, with `FF FF` at
  rows 0, 10, 20, and so on, and the index elsewhere.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-CACHEWR-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHEWR-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHEWR-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHEWR-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHEWR-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHEWR-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHEWR-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHEWR-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHEWR-TC-009` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHEWR-TC-010` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Durability after a crash, which is part of file synchronization, and speed.
