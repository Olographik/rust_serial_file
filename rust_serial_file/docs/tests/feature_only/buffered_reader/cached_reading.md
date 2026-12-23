---
type: test
short_name: CACHERD
status: done
features:
  - ../../../features/single/buffered_reader.md
verified_commit: cb52a4e
---

# Cached row reading

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** A buffered reader returns the same rows as the file,
  whatever its cache size, by position and through three iterator styles.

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

The cache exists for speed only. Users must get the same data as without it, in
every access order.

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
// rust_serial_file::file::buffered_reader
impl<'a> BufferedReader<'a> {
    pub fn new(metadata: &'a FileMetadata) -> Result<Self>;              // cache of about 64 KiB
    pub fn with_capacity(metadata: &'a FileMetadata, row_capacity: usize) -> Result<Self>;
    pub fn reset_capacity(&mut self, row_capacity: usize) -> Result<()>;
    pub fn len(&self) -> u64;                                            // rows at construction
    pub fn is_empty(&self) -> bool;
    pub fn read_row(&mut self, index: u64) -> Result<&[u8]>;
    pub fn read_row_into(&mut self, index: u64, data: &mut [u8]) -> Result<()>;
    pub fn rows(&mut self) -> BufferedRows<'_, 'a>;                      // Iterator<Item = Result<Vec<u8>>>
    pub fn rows_range(&mut self, start: u64, count: u64) -> Result<BufferedRows<'_, 'a>>;
    pub fn iter_rows(&mut self) -> BufferedRowIter<'_, 'a>;
    pub fn iter_rows_range(&mut self, start: u64, count: u64) -> Result<BufferedRowIter<'_, 'a>>;
    pub fn iter_row_slices(&mut self) -> BufferedRowSliceIter<'_, 'a>;
    pub fn iter_row_slices_range(&mut self, start: u64, count: u64) -> Result<BufferedRowSliceIter<'_, 'a>>;
}
impl BufferedRowIter<'_, '_> { pub fn next_into(&mut self, data: &mut [u8]) -> Result<bool>; }
impl BufferedRowSliceIter<'_, '_> { pub fn next(&mut self) -> Option<Result<&[u8]>>; }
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
| `BBT-CACHERD-TC-001` | `F-BUFRD-FR-001`, `F-BUFRD-FR-002`, `F-BUFRD-FR-004`, `F-BUFRD-FR-005`, `F-BUFRD-DS-001`, `F-BUFRD-DS-004` | Rows are the same for every cache size. |
| `BBT-CACHERD-TC-002` | `F-BUFRD-FR-005` | Rows wider than the default cache. |
| `BBT-CACHERD-TC-003` | `F-BUFRD-FR-003`, `F-BUFRD-LP-006` | Reading into a caller's buffer. |
| `BBT-CACHERD-TC-004` | `F-BUFRD-FR-007` | Rows out of range are refused. |
| `BBT-CACHERD-TC-005` | `F-BUFRD-LP-007`, `F-BUFRD-LP-010` | A zero capacity is refused. |
| `BBT-CACHERD-TC-006` | `F-BUFRD-FR-013`, `F-BUFRD-DS-007` | The capacity can change at any time. |
| `BBT-CACHERD-TC-007` | `F-BUFRD-FR-006`, `F-BUFRD-FR-010`, `F-BUFRD-FR-012`, `F-BUFRD-LP-005`, `F-BUFRD-LP-008`, `F-BUFRD-LP-009`, `F-BUFRD-FR-011` | The three iterator styles agree. |
| `BBT-CACHERD-TC-008` | `F-BUFRD-FR-006`, `F-BUFRD-FR-010`, `F-BUFRD-FR-012` | Invalid ranges are refused. |
| `BBT-CACHERD-TC-009` | `F-BUFRD-DS-002` | The row count is fixed at construction. |
| `BBT-CACHERD-TC-010` | `F-BUFRD-DS-005` | A failed read is reported and not cached. |
| `BBT-CACHERD-TC-011` | `F-BUFRD-LP-011` | Several readers work at the same time. |
| `BBT-CACHERD-TC-012` | `F-BUFRD-FR-006`, `F-BUFRD-LP-004` | An empty file has no rows. |

### `BBT-CACHERD-TC-001`

- **Preconditions:** A file with 1 000 rows of 8 bytes, where row `i` is `i` as
  a little-endian `u64`, opened with prefix 0.
- **Steps:**
  1. For the default cache and for capacities 1, 7, 1 000, and 5 000: read
     every row forward, then backward, then the rows `i * 37 % 1000` for `i`
     from 0 to 999.
- **Expected result:** Every row holds its index. `len()` is 1 000.

### `BBT-CACHERD-TC-002`

- **Preconditions:** A file with 3 rows of 100 000 bytes, filled with 1, 2, and
  3.
- **Steps:**
  1. With `new`, read rows 2, 0, and 1.
- **Expected result:** Each row has 100 000 bytes with the expected value.

### `BBT-CACHERD-TC-003`

- **Preconditions:** The file of the first case.
- **Steps:**
  1. Read row 5 into 8 bytes, then into 7 and 9 bytes.
- **Expected result:** The first gives 5. The others return an error.

### `BBT-CACHERD-TC-004`

- **Preconditions:** The file of the first case.
- **Steps:**
  1. Read rows 1 000 and `u64::MAX`, then row 0.
- **Expected result:** The first two return an error. Row 0 is then read
  correctly.

### `BBT-CACHERD-TC-005`

- **Preconditions:** The file of the first case.
- **Steps:**
  1. `with_capacity(.., 0)`.
  2. On a reader of capacity 7 that has read row 3, `reset_capacity(0)`, then
     read row 3.
- **Expected result:** Both zero capacities return an error. Row 3 is read
  correctly afterwards.

### `BBT-CACHERD-TC-006`

- **Preconditions:** A reader of capacity 7 on the file of the first case.
- **Steps:**
  1. Read row 10; `reset_capacity(50)`; read rows 10 and 60;
     `reset_capacity(2)`; read rows 60 and 999; `reset_capacity(2)`; read row
     999.
- **Expected result:** Every row holds its index. `len()` stays 1 000.

### `BBT-CACHERD-TC-007`

- **Preconditions:** A reader of capacity 7 on the file of the first case.
- **Steps:**
  1. Collect all rows with `rows`, with `iter_rows` and `next_into`, and with
     `iter_row_slices`.
  2. Do the same with the ranged versions for `(990, 10)` and `(500, 0)`.
- **Expected result:** The three full results are the 1 000 rows in order. The
  first range gives rows 990 to 999 and the second gives nothing, in the three
  styles. After the end, `next_into` returns `false` and `next` returns `None`.

### `BBT-CACHERD-TC-008`

- **Preconditions:** The file of the first case.
- **Steps:**
  1. Create the three ranged iterators with `(990, 11)`, `(1001, 0)`, and
     `(u64::MAX, 2)`.
- **Expected result:** Each creation returns an error.

### `BBT-CACHERD-TC-009`

- **Preconditions:** A reader on the file of the first case.
- **Steps:**
  1. Append 8 bytes to the path through another `std::fs::File`.
  2. Read `len()` and row 1 000.
- **Expected result:** `len()` is 1 000 and the read returns an error.

### `BBT-CACHERD-TC-010`

- **Preconditions:** A reader of capacity 10 on the file of the first case that
  has read nothing.
- **Steps:**
  1. Shorten the file to 40 bytes with another handle and `set_len`.
  2. Read row 5, then read row 5 again.
  3. Create `rows()` and take items until it ends, at most 1 001 of them.
- **Expected result:** Both reads return an error. The iterator yields an
  error, then `None`.

### `BBT-CACHERD-TC-011`

- **Preconditions:** The file of the first case.
- **Steps:**
  1. In 4 threads (`std::thread::scope`), each with its own reader over the
     same `&FileMetadata`, read all rows.
- **Expected result:** It compiles and every row holds its index.

### `BBT-CACHERD-TC-012`

- **Preconditions:** A new file with row size 8.
- **Steps:**
  1. Create a reader; call `len`, `is_empty`, `rows().next()`, and
     `read_row(0)`.
- **Expected result:** The results are 0, `true`, `None`, and an error.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-CACHERD-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHERD-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHERD-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHERD-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHERD-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHERD-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHERD-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHERD-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHERD-TC-009` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHERD-TC-010` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHERD-TC-011` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-CACHERD-TC-012` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Speed and memory use, and changes of the file by others while a reader
  exists, beyond the cases above.
