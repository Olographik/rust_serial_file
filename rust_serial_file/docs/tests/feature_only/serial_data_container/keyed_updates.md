---
type: test
short_name: KEYUPD
status: done
features:
  - ../../../features/single/serial_data_container.md
verified_commit: cb52a4e
---

# Sorted insertion and keyed updates

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** A sorted collection stays sorted when records are
  inserted or updated by value or by key.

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

Time-series applications rely on the sorted order for searching. An insertion
at the wrong position breaks every later search.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```rust
// rust_serial_file::adapter::abstract_data_container
pub trait SerialDataContainer<T>: SerialDataReader<T> + SerialDataWriter<T> {
    fn serial_auto_insert(&mut self, value: T) -> anyhow::Result<()> where T: PartialOrd<T>;
    fn serial_update<F>(&mut self, index: usize, update: F) -> anyhow::Result<()>
        where F: FnOnce(T) -> anyhow::Result<T>;
    fn serial_update_by_key<K, F>(&mut self, key: &K, update: F) -> anyhow::Result<()>
        where T: PartialOrd<K>, F: FnOnce(Option<T>) -> anyhow::Result<T>;
    fn serial_upsert<K>(&mut self, key: &K, value: T) -> anyhow::Result<usize>
        where T: PartialOrd<K>;                       // returns the index of the record
}
pub trait SerialDataContainerMut<T>: SerialDataContainer<T> {
    fn serial_get_mut(&mut self, index: usize) -> anyhow::Result<&mut T>;
}
// Both are implemented for Vec<T> where T: Clone.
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
| `BBT-KEYUPD-TC-001` | `F-SDATA-FR-001`, `F-SDATA-FR-003`, `F-SDATA-DS-004`, `F-SDATA-DS-001`, `F-SDATA-FR-012`, `F-SDATA-LP-003` | Automatic insertion keeps the order. |
| `BBT-KEYUPD-TC-002` | `F-SDATA-FR-005`, `F-SDATA-FR-009`, `F-SDATA-LP-002` | Updating by position. |
| `BBT-KEYUPD-TC-003` | `F-SDATA-FR-006` | A failed update writes nothing. |
| `BBT-KEYUPD-TC-004` | `F-SDATA-FR-007`, `F-SDATA-FR-008`, `F-SDATA-DS-004`, `F-SDATA-LP-004` | Upsert returns the position used. |
| `BBT-KEYUPD-TC-005` | `F-SDATA-FR-013`, `F-SDATA-LP-007` | Updating by key inserts a missing record. |
| `BBT-KEYUPD-TC-006` | `F-SDATA-FR-004`, `F-SDATA-FR-013`, `F-SDATA-DS-003` | A refused keyed update writes nothing. |
| `BBT-KEYUPD-TC-007` | `F-SDATA-FR-004`, `F-SDATA-FR-008` | An undefined order is an error. |
| `BBT-KEYUPD-TC-008` | `F-SDATA-FR-010`, `F-SDATA-FR-011`, `F-SDATA-LP-005` | Mutable access is checked. |

### `BBT-KEYUPD-TC-001`

- **Preconditions:** `Kv { k: i32, v: i32 }`, `Clone`, whose `PartialEq`,
  `PartialOrd`, `PartialEq<i32>`, and `PartialOrd<i32>` compare `k` only. An
  empty `Vec<Kv>`.
- **Steps:**
  1. Insert (5,1), (1,1), (9,1), (7,1) with `serial_auto_insert`.
  2. Insert (5,2).
- **Expected result:** After the first step the keys are 1, 5, 7, 9. After the
  second there are still 4 records and the record with key 5 has the value 2.

### `BBT-KEYUPD-TC-002`

- **Preconditions:** A vector with the pairs (1,1), (2,2).
- **Steps:**
  1. `serial_update(1, |r| Ok(Kv { v: r.v * 10, ..r }))`.
- **Expected result:** The records are (1,1) and (2,20).

### `BBT-KEYUPD-TC-003`

- **Preconditions:** The vector of the previous case, before its step.
- **Steps:**
  1. `serial_update(0, |_| Err(anyhow!("no")))`.
  2. `serial_update(2, ..)` with a closure that sets a flag.
- **Expected result:** Both return an error; the first contains `no`. The flag
  is not set. The vector is unchanged.

### `BBT-KEYUPD-TC-004`

- **Preconditions:** A vector with the keys 10, 20, 30, all with value 0.
- **Steps:**
  1. Call `serial_upsert(&k, Kv { k, v: 1 })` for `k` = 5, 20, 25, and 40, in
     that order.
- **Expected result:** The returned positions are 0, 2, 3, and 5. The keys are
  5, 10, 20, 25, 30, 40. Only 10 and 30 still have value 0.

### `BBT-KEYUPD-TC-005`

- **Preconditions:** A vector with the pairs (10,1), (30,3).
- **Steps:**
  1. `serial_update_by_key(&10, f)` and `serial_update_by_key(&20, f)`, where
     `f` records its argument, counts its calls, and returns the record with
     its value plus 1, or `(20, 7)` when it receives `None`.
- **Expected result:** The first call receives `Some((10,1))` and the second
  receives `None`. Each closure runs once. The records are (10,2), (20,7),
  (30,3).

### `BBT-KEYUPD-TC-006`

- **Preconditions:** The vector of the previous case, before its step.
- **Steps:**
  1. `serial_update_by_key(&20, |_| Err(anyhow!("no")))`.
- **Expected result:** It returns an error containing `no`. The vector is
  unchanged.

### `BBT-KEYUPD-TC-007`

- **Preconditions:** `let mut f = vec![1.0_f64, 2.0];`
- **Steps:**
  1. `f.serial_auto_insert(f64::NAN)`, then `f.serial_upsert(&f64::NAN, 5.0)`.
- **Expected result:** Both return an error, without panic. The vector is
  `[1.0, 2.0]`.

### `BBT-KEYUPD-TC-008`

- **Preconditions:** `let mut v = vec![1, 2];`
- **Steps:**
  1. `*v.serial_get_mut(1)? = 9`, then `v.serial_get_mut(2)`.
- **Expected result:** `v` is `[1, 9]`. The second call returns an error.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-KEYUPD-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-KEYUPD-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-KEYUPD-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-KEYUPD-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-KEYUPD-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-KEYUPD-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-KEYUPD-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-KEYUPD-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- The same operations on files, which the test of the typed file collection
  covers.
