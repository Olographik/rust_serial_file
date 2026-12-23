---
type: test
short_name: LAYOUT
status: done
features:
  - ../../../features/single/file_metadata.md
verified_commit: cb52a4e
---

# Prefix, truncation, and reserved rows

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** The metadata prefix can be replaced, rows removed from
  either end, and space reserved, without losing the remaining data.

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

These operations move or cut data inside an existing file, so a mistake loses
user data.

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
    pub fn file_len(&self) -> Result<u64>;
    pub fn element_count(&self) -> Result<u64>;
    pub fn data_offset(&self) -> u64;
    pub fn get_raw_metadata(&self, metadata: &mut [u8]) -> Result<()>;   // exactly data_offset bytes
    pub fn update_raw_metadata(&mut self, metadata: &[u8]) -> Result<()>;
    pub fn truncate_rows(&mut self, row_count: u64) -> Result<()>;       // keeps the first rows
    pub fn truncate_rows_front(&mut self, row_count: u64) -> Result<()>; // keeps the last rows
    pub fn reserve_rows(&mut self, new_count: u64) -> Result<()>;
    pub fn append_row(&mut self, row: &[u8]) -> Result<()>;
}
// Result is anyhow::Result. The prefix is the first `data_offset` bytes.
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
| `BBT-LAYOUT-TC-001` | `F-FMETA-FR-010`, `F-FMETA-LP-006` | The prefix is read exactly. |
| `BBT-LAYOUT-TC-002` | `F-FMETA-FR-010`, `F-FMETA-LP-004` | A short file has no prefix to read. |
| `BBT-LAYOUT-TC-003` | `F-FMETA-FR-011`, `F-FMETA-DS-005`, `F-FMETA-DS-006` | Replacing the prefix keeps the rows. |
| `BBT-LAYOUT-TC-004` | `F-FMETA-FR-012`, `F-FMETA-FR-013`, `F-FMETA-DS-007`, `F-FMETA-LP-009` | Truncation keeps the requested end. |
| `BBT-LAYOUT-TC-005` | `F-FMETA-FR-023`, `F-FMETA-DS-016` | Reserved rows are not counted. |
| `BBT-LAYOUT-TC-006` | `F-FMETA-DS-002`, `F-FMETA-DS-016` | A reservation is not remembered by another opening. |
| `BBT-LAYOUT-TC-007` | `F-FMETA-FR-023` | An impossible reservation is refused. |

### `BBT-LAYOUT-TC-001`

- **Preconditions:** A file containing `HEADaabb`, row size 2, prefix 4.
- **Steps:**
  1. Read the prefix into 4 bytes, then into 3 bytes, then into 5 bytes.
- **Expected result:** The first call returns `HEAD`. The others return an
  error.

### `BBT-LAYOUT-TC-002`

- **Preconditions:** A file containing `HE`, row size 2, prefix 4.
- **Steps:**
  1. Read the prefix into 4 bytes.
- **Expected result:** It returns an error.

### `BBT-LAYOUT-TC-003`

- **Preconditions:** A file containing `HEADaabbc`, row size 2, prefix 4.
- **Steps:**
  1. Replace the prefix with `head`, then with `LONGER`, then with `S`, then
     with an empty prefix. Read the file and `data_offset()` after each step.
- **Expected result:** The file is `headaabbc`, `LONGERaabbc`, `Saabbc`, and
  `aabbc`. The offset is 4, 6, 1, and 0. The count is 2 after each step.

### `BBT-LAYOUT-TC-004`

- **Preconditions:** For each step, a new file containing `Haabbccd`, row size
  2, prefix 1.
- **Steps:**
  1. `truncate_rows(2)`.
  2. `truncate_rows_front(2)`.
  3. `truncate_rows(0)`.
  4. `truncate_rows(4)`, then `truncate_rows_front(4)`.
- **Expected result:** The files are `Haabb`, `Hbbcc`, and `H`. The two calls
  of the last step return an error and the file is still `Haabbccd`.

### `BBT-LAYOUT-TC-005`

- **Preconditions:** A file containing `Haa`, row size 2, prefix 1.
- **Steps:**
  1. `reserve_rows(4)`; read the length, the count, and the file.
  2. `reserve_rows(2)`; read the length.
  3. Append `bb`; read the length, the count, and the file.
- **Expected result:** After the first step the length is 9, the count is 1,
  and the six new bytes are zero. The second step changes nothing. After the
  append the length is still 9, the count is 2, and the file starts with
  `Haabb`.

### `BBT-LAYOUT-TC-006`

- **Preconditions:** The file at the end of the first step of the previous
  case.
- **Steps:**
  1. Drop the object and open the file again with the same arguments. Read the
     count.
- **Expected result:** The count is 4, because every complete row of the file
  is then a row.

### `BBT-LAYOUT-TC-007`

- **Preconditions:** A file containing `aa`, row size 2, no prefix.
- **Steps:**
  1. `reserve_rows(u64::MAX)`.
- **Expected result:** It returns an error. The file is still `aa`.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-LAYOUT-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-LAYOUT-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-LAYOUT-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-LAYOUT-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-LAYOUT-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-LAYOUT-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-LAYOUT-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Durability of the changes after a crash, and concurrent changes through
  several handles.
