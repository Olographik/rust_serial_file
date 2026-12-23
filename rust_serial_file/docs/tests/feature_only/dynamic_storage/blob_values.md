---
type: test
short_name: BLOBVAL
status: done
features:
  - ../../../features/single/dynamic_storage.md
verified_commit: cb52a4e
---

# Values in a blob file

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** Variable-length values are stored, reread, replaced,
  and freed, with an exact file layout and reuse of the freed space.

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

Applications keep only a reference to each value. A wrong reference or layout
would return the data of another record.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```rust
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
    pub fn sync_data(&mut self) -> Result<()>;
    pub fn sync_all(&mut self) -> Result<()>;
}
// Result is anyhow::Result.
//
// File format, little-endian. Header, 16 bytes: "RSFBLOB1", version u16 = 1,
// then 6 zero bytes. Then blocks, one after the other: state u32 (1 live, 0
// free), capacity u32, and `capacity` bytes. A new block has the value length
// rounded up to a multiple of 8 as capacity. `BlobRef::offset` is the position
// of the first value byte, 8 bytes after the block start. A value is written to
// the free block with the smallest sufficient capacity, else appended. The
// block is split when at least 16 bytes would be left. A value that no longer
// fits its block moves, and its old block becomes free. Neighbouring free blocks
// merge, and free space at the end of the file is removed.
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
| `BBT-BLOBVAL-TC-001` | `F-DYNSTO-FR-001`, `F-DYNSTO-DS-001` | A new file has only its header. |
| `BBT-BLOBVAL-TC-002` | `F-DYNSTO-FR-002`, `F-DYNSTO-FR-003`, `F-DYNSTO-DS-002`, `F-DYNSTO-DS-003`, `F-DYNSTO-DS-004` | Values have exact positions. |
| `BBT-BLOBVAL-TC-003` | `F-DYNSTO-FR-003` | Strings are checked. |
| `BBT-BLOBVAL-TC-004` | `F-DYNSTO-FR-002`, `F-DYNSTO-FR-004`, `F-DYNSTO-FR-005` | Empty values take no space. |
| `BBT-BLOBVAL-TC-005` | `F-DYNSTO-FR-004`, `F-DYNSTO-DS-004` | A value is replaced in place while it fits. |
| `BBT-BLOBVAL-TC-006` | `F-DYNSTO-FR-002`, `F-DYNSTO-DS-004`, `F-DYNSTO-DS-005` | Freed space is reused by best fit. |
| `BBT-BLOBVAL-TC-007` | `F-DYNSTO-FR-005`, `F-DYNSTO-FR-006` | Neighbouring free blocks merge. |
| `BBT-BLOBVAL-TC-008` | `F-DYNSTO-FR-014` | Invalid references are refused. |
| `BBT-BLOBVAL-TC-009` | `F-DYNSTO-FR-001`, `F-DYNSTO-DS-005` | Reopening rebuilds the same state. |
| `BBT-BLOBVAL-TC-010` | `F-DYNSTO-DS-006` | Damaged files are refused. |
| `BBT-BLOBVAL-TC-011` | `F-DYNSTO-FR-009` | An interrupted compaction blocks opening. |
| `BBT-BLOBVAL-TC-012` | `F-DYNSTO-FR-013` | Synchronization keeps the values. |
| `BBT-BLOBVAL-TC-013` | `F-DYNSTO-LP-001` | Several threads can read at the same time. |

### `BBT-BLOBVAL-TC-001`

- **Preconditions:** None.
- **Steps:**
  1. Open a missing path, drop the object, and read the bytes. Open it again
     and read `stats()`.
- **Expected result:** The bytes are
  `52 53 46 42 4C 4F 42 31 01 00 00 00 00 00 00 00`. The statistics have
  `file_len` 16 and every other field 0.

### `BBT-BLOBVAL-TC-002`

- **Preconditions:** A new file.
- **Steps:**
  1. Write `hello`, `12345678`, and `123456789`. Read each back with `read`,
     and the first with `read_into` into 5, then 4 bytes.
  2. Read the file bytes 16 to 28.
- **Expected result:** The references are (24, 5), (40, 8), and (56, 9), as
  (offset, length). The values are equal; reading into 4 bytes returns an
  error. The bytes are `01 00 00 00 08 00 00 00` followed by `hello`. The file
  is 72 bytes long.

### `BBT-BLOBVAL-TC-003`

- **Preconditions:** A new file.
- **Steps:**
  1. Write `température 21 °C` with `write_str` and read it with `read_string`.
  2. Write the bytes `FF FE`; call `read_string` and `read`.
- **Expected result:** The string is equal. The second `read_string` returns an
  error and `read` returns `FF FE`.

### `BBT-BLOBVAL-TC-004`

- **Preconditions:** A new file.
- **Steps:**
  1. Write an empty value; read it; free it. Write `x`, update it with an empty
     value, and read `stats()`.
- **Expected result:** The first reference is `EMPTY`, its value is empty, and
  freeing it succeeds. The update returns `EMPTY` and `file_len` is 16.

### `BBT-BLOBVAL-TC-005`

- **Preconditions:** A new file with `abc`, then `tail`.
- **Steps:**
  1. Update `abc` with `ab`, then with `12345678`, then with `123456789`, using
     each time the last returned reference. Read the last value. Read with the
     reference returned by the second update.
- **Expected result:** The references are (24, 2), (24, 8), and (56, 9). The
  value is `123456789`. The old reference returns an error. The statistics show
  1 free block, `free_bytes` 16, and `largest_free_block` 8. `tail` is
  unchanged.

### `BBT-BLOBVAL-TC-006`

- **Preconditions:** A new file with values of 64, 3, 24, and 3 bytes, written
  in this order. The first and third are freed. The file is 152 bytes long.
- **Steps:**
  1. Write 20 bytes, then 40 bytes, then 9 bytes.
- **Expected result:** The references are (112, 20), (24, 40), and (72, 9). The
  file is still 152 bytes long and there is no free block. The three values and
  the two old ones are read back correctly.

### `BBT-BLOBVAL-TC-007`

- **Preconditions:** A new file with five values of 8 bytes; the file is 96
  bytes long.
- **Steps:**
  1. Free the second and the fourth; read `stats()`. Free the third; read it.
     Free the fifth; read it. Read the first value.
- **Expected result:** There are 2 free blocks; then 1, with `free_bytes` 48
  and `largest_free_block` 40; then 0, with `file_len` 32 and 1 live block. The
  first value is unchanged.

### `BBT-BLOBVAL-TC-008`

- **Preconditions:** A new file with a value of 16 bytes (A), one of 6 bytes
  (B), and one of 5 bytes (C), then one of 3 bytes. C is freed.
- **Steps:**
  1. For each of these references, call `read`, `update` with `x`, and `free`:
     (0, 1), (16, 4), (32, 4), (offset of A, 17), (offset of C, 5), (10000, 1),
     and (`u64::MAX`, 1).
- **Expected result:** Every call returns an error, without panic. The file
  bytes are unchanged.

### `BBT-BLOBVAL-TC-009`

- **Preconditions:** The file of the best-fit case, before its step.
- **Steps:**
  1. Read `stats()`, drop the object, open it again, and read `stats()`. Write
     20 bytes.
- **Expected result:** Both statistics are equal. The new value is at offset
  112.

### `BBT-BLOBVAL-TC-010`

- **Preconditions:** A valid file with one value of 8 bytes (32 bytes long).
- **Steps:**
  1. For each change, applied to a new copy, open the copy: first byte set to
     `X`; byte 8 set to 2; the last byte removed; 3 bytes added at the end.
- **Expected result:** Every open returns an error.

### `BBT-BLOBVAL-TC-011`

- **Preconditions:** A valid blob file `v.blob`.
- **Steps:**
  1. Create an empty file `v.blob.compact` in the same directory and open
     `v.blob`. Remove it and open `v.blob` again.
- **Expected result:** The first open returns an error whose text contains
  `v.blob.compact`. The second succeeds.

### `BBT-BLOBVAL-TC-012`

- **Preconditions:** A new file with one value.
- **Steps:**
  1. Call `sync_data()` and `sync_all()`; open the path with a second object
     and read the value.
- **Expected result:** Both succeed and the value is equal.

### `BBT-BLOBVAL-TC-013`

- **Preconditions:** A new file with 100 values, where value `i` is the decimal
  text of `i`.
- **Steps:**
  1. Share one `&BlobFile` between 4 threads with `std::thread::scope`; each
     reads every value.
- **Expected result:** It compiles and every value is correct.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-BLOBVAL-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-009` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-010` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-011` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-012` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BLOBVAL-TC-013` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Values larger than available memory, and compaction, which has its own test.
