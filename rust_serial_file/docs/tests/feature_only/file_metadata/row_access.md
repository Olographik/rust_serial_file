---
type: test
short_name: ROWACC
status: done
features:
  - ../../../features/single/file_metadata.md
verified_commit: cb52a4e
---

# Raw row access

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** Fixed-size rows are read, written, appended, and
  inserted by index, and invalid requests change nothing.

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

`FileMetadata` is the layer that decides where each row is stored. An error
here corrupts every file built on it.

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
    pub fn new(file: std::fs::File, element_size: u64, data_offset: u64) -> Result<Self>;
    pub fn file_len(&self) -> Result<u64>;            // physical bytes
    pub fn element_count(&self) -> Result<u64>;       // complete rows
    pub fn data_offset(&self) -> u64;
    pub fn element_size(&self) -> u64;
    pub fn read_row(&self, index: u64, data: &mut [u8]) -> Result<()>;
    pub fn write_row(&mut self, index: u64, row: &[u8]) -> Result<()>;   // existing rows only
    pub fn read_rows(&self, start: u64, data: &mut [u8]) -> Result<()>;
    pub fn write_rows(&mut self, start: u64, data: &[u8]) -> Result<()>; // start <= count
    pub fn append_row(&mut self, row: &[u8]) -> Result<()>;
    pub fn insert_row(&mut self, index: u64, row: &[u8]) -> Result<()>;  // index <= count
    pub fn iter_rows(&self) -> Result<FileRowIter<'_>>;
    pub fn iter_rows_range(&self, start: u64, count: u64) -> Result<FileRowIter<'_>>;
    pub fn rows(&self) -> Result<FileRows<'_>>;       // Iterator<Item = Result<Vec<u8>>>
    pub fn rows_range(&self, start: u64, count: u64) -> Result<FileRows<'_>>;
}
impl FileRowIter<'_> {
    pub fn next_into(&mut self, data: &mut [u8]) -> Result<bool>;        // false at the end
}
// Result is anyhow::Result. Rows start at byte `data_offset`; row i takes
// `element_size` bytes from `data_offset + i * element_size`.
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
| `BBT-ROWACC-TC-001` | `F-FMETA-FR-001`, `F-FMETA-FR-003`, `F-FMETA-FR-009`, `F-FMETA-FR-015`, `F-FMETA-DS-001`, `F-FMETA-DS-004` | Opening creates a missing file and preserves an existing one. |
| `BBT-ROWACC-TC-002` | `F-FMETA-LP-003`, `F-FMETA-FR-002` | A zero row size is refused. |
| `BBT-ROWACC-TC-003` | `F-FMETA-DS-002` | A prefix longer than the file gives no rows. |
| `BBT-ROWACC-TC-004` | `F-FMETA-FR-014`, `F-FMETA-DS-008`, `F-FMETA-LP-006`, `F-FMETA-LP-008` | Rows are read and replaced in place. |
| `BBT-ROWACC-TC-005` | `F-FMETA-FR-018`, `F-FMETA-FR-019`, `F-FMETA-DS-011`, `F-FMETA-DS-012`, `F-FMETA-LP-014`, `F-FMETA-LP-016` | A block write replaces and extends without gaps. |
| `BBT-ROWACC-TC-006` | `F-FMETA-FR-020`, `F-FMETA-DS-013`, `F-FMETA-DS-003`, `F-FMETA-LP-015` | Appending adds one row at the end. |
| `BBT-ROWACC-TC-007` | `F-FMETA-FR-021`, `F-FMETA-DS-014` | Inserting shifts the following rows. |
| `BBT-ROWACC-TC-008` | `F-FMETA-FR-022`, `F-FMETA-DS-015`, `F-FMETA-FR-004` | A missing prefix is filled with zeros. |
| `BBT-ROWACC-TC-009` | `F-FMETA-FR-016`, `F-FMETA-FR-017`, `F-FMETA-DS-009`, `F-FMETA-DS-010`, `F-FMETA-LP-012`, `F-FMETA-LP-013` | Both iterator styles visit the rows in order. |
| `BBT-ROWACC-TC-010` | `F-FMETA-LP-005`, `F-FMETA-LP-018` | Several threads can read at the same time. |
| `BBT-ROWACC-TC-011` | `F-FMETA-FR-008` | Changes of the file length by others are observed. |
| `BBT-ROWACC-TC-012` | `F-FMETA-FR-006`, `F-FMETA-FR-007`, `F-FMETA-LP-001`, `F-FMETA-LP-002`, `F-FMETA-LP-010` | The file is owned and cannot be cloned. |

### `BBT-ROWACC-TC-001`

- **Preconditions:** None.
- **Steps:**
  1. Open a missing path with `open_or_create(path, 2, 3)`; read `file_len`,
     `element_count`, `element_size`, and `data_offset`; drop it.
  2. Write the 8 bytes `HDRabcde` to the path with `std::fs::write` and open it
     again with the same arguments.
- **Expected result:** The first open creates an empty file: 0, 0, 2, 3. The
  second reports length 8 and 2 rows, and the file still contains `HDRabcde`.

### `BBT-ROWACC-TC-002`

- **Preconditions:** None.
- **Steps:**
  1. Call `open_or_create(path, 0, 0)` and `FileMetadata::new(file, 0, 0)` with
     any open file.
- **Expected result:** Both return an error.

### `BBT-ROWACC-TC-003`

- **Preconditions:** None.
- **Steps:**
  1. Write the 2 bytes `ab` to a file and open it with row size 2 and prefix
     10. Read `element_count`.
- **Expected result:** The count is 0, without error or panic.

### `BBT-ROWACC-TC-004`

- **Preconditions:** A file containing `Haabbcc`, row size 2, prefix 1.
- **Steps:**
  1. Read row 1 into a 2-byte buffer.
  2. Write `XY` to row 1.
  3. Try to read row 3, to write row 3, to read row 0 into 1 byte, and to write
     3 bytes to row 0.
- **Expected result:** Row 1 is `bb`. The file becomes `HaaXYcc`. The four last
  calls return an error and leave the file at `HaaXYcc`.

### `BBT-ROWACC-TC-005`

- **Preconditions:** A file containing `aabbcc`, row size 2, no prefix.
- **Steps:**
  1. Write the 4 bytes `1122` with `write_rows(2, ..)`.
  2. Read rows 0 to 3 with one `read_rows(0, ..)` into 8 bytes.
  3. Call `write_rows` with start 5 and the bytes `zz`, with start 0 and the
     bytes `abc`, with start 4 and no bytes, and with start 5 and no bytes.
- **Expected result:** The file becomes `aabb1122` with 4 rows, and the block
  read returns the same 8 bytes. The write at 5 (a gap) and the write of 3
  bytes return an error. The empty write at 4 succeeds and the empty write at 5
  returns an error. The file is still `aabb1122`.

### `BBT-ROWACC-TC-006`

- **Preconditions:** A file containing `aabbc`, row size 2, no prefix: the last
  byte is an incomplete row.
- **Steps:**
  1. Read `element_count`, then append `ZZ`.
- **Expected result:** The count is 2, then 3. The file is `aabbZZ`: the
  incomplete byte was overwritten.

### `BBT-ROWACC-TC-007`

- **Preconditions:** A file containing `aabbcc`, row size 2, no prefix.
- **Steps:**
  1. Insert `00` at index 0, then `11` at index 2, then `99` at index 5.
  2. Insert `XX` at index 7.
- **Expected result:** The file is `00aa11bbcc99` with 6 rows. The last call
  returns an error and changes nothing.

### `BBT-ROWACC-TC-008`

- **Preconditions:** A missing file opened with row size 2 and prefix 3.
- **Steps:**
  1. Append `ab`.
- **Expected result:** The file is the bytes `00 00 00` followed by `ab`. The
  count is 1.

### `BBT-ROWACC-TC-009`

- **Preconditions:** A file containing `aabbcc`, row size 2, no prefix.
- **Steps:**
  1. Collect `rows()` and `rows_range(1, 2)`.
  2. Loop over `iter_rows()` with `next_into` and a 2-byte buffer until it
     returns `false`; call it once more.
  3. Create `rows_range(2, 2)`, `iter_rows_range(0, 4)`, and
     `rows_range(3, 0)`.
- **Expected result:** The first two are `aa bb cc` and `bb cc`. The loop gives
  `aa bb cc`, then `false`, then `false` again. The ranges `(2, 2)` and
  `(0, 4)` return an error at creation. The range `(3, 0)` is valid and yields
  nothing.

### `BBT-ROWACC-TC-010`

- **Preconditions:** A file with 1 000 rows of 8 bytes, where row `i` is `i` as
  a little-endian `u64`.
- **Steps:**
  1. Share one `&FileMetadata` between 4 threads with `std::thread::scope`.
     Each reads all rows in a different order (forward, backward, even then
     odd, odd then even).
- **Expected result:** Every read returns the value of its row.

### `BBT-ROWACC-TC-011`

- **Preconditions:** A file containing `aabb`, row size 2, opened as `m`.
- **Steps:**
  1. Append `cc` to the path with another `std::fs::File` opened for appending.
  2. Read `m.file_len()` and `m.element_count()`.
- **Expected result:** They are 6 and 3.

### `BBT-ROWACC-TC-012`

- **Preconditions:** Two separate binary targets.
- **Steps:**
  1. Compile `fn f<T: Clone>() {}` called with `FileMetadata`.
  2. Compile a program that passes `file` to `FileMetadata::new(file, 2, 0)`
     and then calls `file.metadata()`.
- **Expected result:** The first compilation fails because `Clone` is not
  implemented. The second fails because `file` was moved.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-ROWACC-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-ROWACC-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-ROWACC-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-ROWACC-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-ROWACC-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-ROWACC-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-ROWACC-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-ROWACC-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-ROWACC-TC-009` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-ROWACC-TC-010` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-ROWACC-TC-011` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-ROWACC-TC-012` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Metadata resizing, truncation, and reserved rows, which are in the test of
  layout changes. Failures of the operating system.
