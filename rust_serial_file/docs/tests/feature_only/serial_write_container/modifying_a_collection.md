---
type: test
short_name: MODCOLL
status: done
features:
  - ../../../features/single/serial_write_container.md
verified_commit: cb52a4e
---

# Modifying a collection

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** Records are appended, inserted, replaced, and removed
  by position, and a refused request changes nothing.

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

Applications modify vectors and files through the same trait, so the resulting
order and the handling of invalid positions must be exact.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```rust
// rust_serial_file::adapter::abstract_serial_write
pub trait SerialDataWriter<T> {
    fn serial_write(&mut self, value: T) -> anyhow::Result<()>;                   // append
    fn serial_insert(&mut self, index: usize, value: T) -> anyhow::Result<()>;    // index <= length
    fn serial_write_at(&mut self, index: usize, value: T) -> anyhow::Result<()>;  // replace
    fn serial_remove(&mut self, index: usize) -> anyhow::Result<()>;
    fn serial_remove_get(&mut self, index: usize) -> anyhow::Result<T>;
    fn serial_clear(&mut self) -> anyhow::Result<()>;
    fn serial_truncate(&mut self, len: usize) -> anyhow::Result<()>;
}
impl<T> SerialDataWriter<T> for Vec<T>;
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
| `BBT-MODCOLL-TC-001` | `F-SWRITE-FR-001`, `F-SWRITE-FR-003`, `F-SWRITE-FR-009` | Appending adds at the end. |
| `BBT-MODCOLL-TC-002` | `F-SWRITE-FR-004`, `F-SWRITE-FR-011` | Inserting keeps the order of the others. |
| `BBT-MODCOLL-TC-003` | `F-SWRITE-FR-005` | Replacing changes one record. |
| `BBT-MODCOLL-TC-004` | `F-SWRITE-FR-006`, `F-SWRITE-FR-012` | Removing closes the gap. |
| `BBT-MODCOLL-TC-005` | `F-SWRITE-FR-007`, `F-SWRITE-FR-008` | Clearing and truncating. |
| `BBT-MODCOLL-TC-006` | `F-SWRITE-LP-001`, `F-SWRITE-LP-004`, `F-SWRITE-LP-005`, `F-SWRITE-LP-002`, `F-SWRITE-LP-003` | Records need not be cloneable. |
| `BBT-MODCOLL-TC-007` | `F-SWRITE-FR-001`, `F-SWRITE-DS-001` | A caller can be generic over the storage. |
| `BBT-MODCOLL-TC-008` | `F-SWRITE-FR-010`, `F-SWRITE-DS-004` | A failing backend reports its error. |

### `BBT-MODCOLL-TC-001`

- **Preconditions:** `let mut v = vec![1, 2];`
- **Steps:**
  1. `v.serial_write(3)`.
- **Expected result:** It succeeds and `v` is `[1, 2, 3]`.

### `BBT-MODCOLL-TC-002`

- **Preconditions:** `let mut v = vec![1, 2];`
- **Steps:**
  1. Insert 0 at index 0, 9 at index 2, and 5 at index 4.
  2. Insert 7 at index 6.
- **Expected result:** The first three succeed and `v` is `[0, 1, 9, 2, 5]`.
  The last returns an error and `v` is unchanged.

### `BBT-MODCOLL-TC-003`

- **Preconditions:** `let mut v = vec![1, 2, 3];`
- **Steps:**
  1. Replace index 1 with 8.
  2. Replace index 3 with 9.
- **Expected result:** `v` is `[1, 8, 3]`. The second call returns an error and
  changes nothing.

### `BBT-MODCOLL-TC-004`

- **Preconditions:** `let mut v = vec![1, 2, 3, 4];`
- **Steps:**
  1. `serial_remove(0)`.
  2. `serial_remove_get(1)`.
  3. `serial_remove(2)`, then `serial_remove_get(2)`.
- **Expected result:** The first succeeds. The second returns 3. The last two
  return an error. `v` is `[2, 4]`.

### `BBT-MODCOLL-TC-005`

- **Preconditions:** `let mut v = vec![1, 2, 3];`
- **Steps:**
  1. `serial_truncate(5)`, then `serial_truncate(3)`, then
     `serial_truncate(1)`.
  2. `serial_clear()` twice.
- **Expected result:** `v` stays `[1, 2, 3]` twice, then is `[1]`, then is
  empty. Every call succeeds.

### `BBT-MODCOLL-TC-006`

- **Preconditions:** `struct Token(String);` without any derive.
- **Steps:**
  1. In a `Vec<Token>`, append two tokens, insert one at index 0, replace index
     1, and take index 0 with `serial_remove_get`.
- **Expected result:** It compiles and runs. The returned token is the one
  inserted at index 0, and two tokens remain.

### `BBT-MODCOLL-TC-007`

- **Preconditions:** None.
- **Steps:**
  1. Write `fn fill<W: SerialDataWriter<i32>>(w: &mut W) -> anyhow::Result<()>`
     that appends 1 and 2, and call it with a `Vec<i32>`.
- **Expected result:** It compiles and the vector is `[1, 2]`.

### `BBT-MODCOLL-TC-008`

- **Preconditions:** A backend written for the test: a `Vec<i32>` that refuses
  with `anyhow!("full")` when it holds 2 records.
- **Steps:**
  1. Call the function of the previous case, then append once more.
- **Expected result:** The first call succeeds. The append returns an error
  whose text contains `full`, and the backend still holds 2 records.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-MODCOLL-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-MODCOLL-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-MODCOLL-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-MODCOLL-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-MODCOLL-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-MODCOLL-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-MODCOLL-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-MODCOLL-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Writing to files through `StructFile`, and durability.
