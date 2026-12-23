---
type: test
short_name: READSRCH
status: done
features:
  - ../../../features/single/serial_read_container.md
verified_commit: cb52a4e
---

# Reading and searching a collection

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** Records are read by position, iterated, and found by
  binary search through one interface, with distinguishable errors.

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

Applications read vectors and files through the same trait, so its results and
errors must be the same for every storage.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```rust
// rust_serial_file::adapter::abstract_serial_read
pub trait SerialDataReader<T> {
    type Iter<'a>: Iterator<Item = anyhow::Result<T>> where Self: 'a, T: 'a;
    fn serial_len(&self) -> usize;
    fn serial_get(&self, index: usize) -> anyhow::Result<T>;
    fn serial_iter(&self) -> anyhow::Result<Self::Iter<'_>>;
    // The methods below have default implementations.
    fn serial_is_empty(&self) -> bool;
    fn serial_first(&self) -> anyhow::Result<T>;
    fn serial_last(&self) -> anyhow::Result<T>;
    fn serial_find(&self, value: &T) -> anyhow::Result<Option<usize>> where T: PartialOrd<T>;
    fn serial_find_by<K>(&self, key: &K) -> anyhow::Result<Option<usize>> where T: PartialOrd<K>;
    fn serial_find_by_ordering<F>(&self, comparator: F) -> anyhow::Result<Option<usize>>
        where F: FnMut(&T) -> std::cmp::Ordering;    // ordering of the record relative to the target
    fn serial_find_with_context(&self, value: &T, context: &mut SearchContext)
        -> anyhow::Result<Option<usize>> where T: PartialOrd<T>;
    fn serial_find_and_get(&self, value: &T) -> anyhow::Result<Option<T>> where T: PartialOrd<T>;
    fn serial_find_by_and_get<K>(&self, key: &K) -> anyhow::Result<Option<T>> where T: PartialOrd<K>;
}
impl<T: Clone> SerialDataReader<T> for Vec<T>;

#[derive(Debug)]
pub enum SerialDataReaderError { IndexOutOfBounds { .. }, EmptyCollection, UndefinedOrdering }
// Returned inside anyhow::Error: use error.downcast_ref::<SerialDataReaderError>().

// utils::search::search_type
pub struct SearchContext(pub Option<usize>);          // none(), of(index)
// After a search it holds the index of the match, else the index just before
// the target's position, else the index just after it.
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
  utils = { path = "<product>/utils" }
  ```
- **Data:** Given in each case. Each case uses its own temporary folder when it
  needs files. Unless stated otherwise, letters and digits given as file
  content or rows are ASCII bytes.
- **Cleanup:** Remove the package and the temporary folders.

## Test cases

| ID | Requirement IDs | Behavior verified |
|---|---|---|
| `BBT-READSRCH-TC-001` | `F-SREAD-FR-001`, `F-SREAD-FR-003`, `F-SREAD-FR-004`, `F-SREAD-FR-006`, `F-SREAD-LP-001`, `F-SREAD-LP-003` | Positions, ends, and length. |
| `BBT-READSRCH-TC-002` | `F-SREAD-FR-003`, `F-SREAD-FR-004`, `F-SREAD-FR-010` | Missing records are distinguishable errors. |
| `BBT-READSRCH-TC-003` | `F-SREAD-FR-005`, `F-SREAD-FR-009`, `F-SREAD-LP-002`, `F-SREAD-LP-010`, `F-SREAD-FR-008`, `F-SREAD-LP-005` | Iteration visits each record once, in order. |
| `BBT-READSRCH-TC-004` | `F-SREAD-FR-011`, `F-SREAD-FR-013` | Values are found by binary search. |
| `BBT-READSRCH-TC-005` | `F-SREAD-FR-011`, `F-SREAD-LP-006` | Records are found by key and by comparator. |
| `BBT-READSRCH-TC-006` | `F-SREAD-FR-012` | A search can return the record. |
| `BBT-READSRCH-TC-007` | `F-SREAD-FR-012` | A context never changes the result. |
| `BBT-READSRCH-TC-008` | `F-SREAD-LP-007` | An undefined comparison is an error. |
| `BBT-READSRCH-TC-009` | `F-SREAD-FR-005`, `F-SREAD-FR-007`, `F-SREAD-LP-009`, `F-SREAD-LP-008` | Backend failures are reported by reads and searches. |

### `BBT-READSRCH-TC-001`

- **Preconditions:** `let v = vec![10, 20, 30];`
- **Steps:**
  1. Call `serial_len`, `serial_is_empty`, `serial_get(0)`, `serial_get(2)`,
     `serial_first`, and `serial_last`.
- **Expected result:** The results are 3, `false`, 10, 30, 10, and 30.

### `BBT-READSRCH-TC-002`

- **Preconditions:** `v` of the first case and `let e: Vec<i32> = vec![];`
- **Steps:**
  1. Call `v.serial_get(3)`, `e.serial_first()`, `e.serial_last()`, and
     `e.serial_is_empty()`.
- **Expected result:** The first error downcasts to
  `SerialDataReaderError::IndexOutOfBounds`, whatever its fields. The next two
  downcast to `EmptyCollection`. The last call returns `true`.

### `BBT-READSRCH-TC-003`

- **Preconditions:** `v` of the first case, used through `&v` only.
- **Steps:**
  1. Iterate with `serial_iter` and call `serial_get(0)` and `serial_find(&30)`
     between the items.
- **Expected result:** The items are 10, 20, 30. Each `serial_get(0)` returns
  10 and each search returns `Some(2)`.

### `BBT-READSRCH-TC-004`

- **Preconditions:** `let s = vec![1, 3, 5, 7, 9];`
- **Steps:**
  1. Call `serial_find` for 1, 5, 9, 0, 4, and 10.
  2. Call `serial_find(&1)` on an empty vector.
- **Expected result:** The results are `Some(0)`, `Some(2)`, `Some(4)`, and
  `None` three times. The empty vector gives `None`.

### `BBT-READSRCH-TC-005`

- **Preconditions:** `struct Kv { k: i32, v: i32 }`, `Clone`, with
  `PartialEq<i32>` and `PartialOrd<i32>` comparing `k`; a vector with the pairs
  (1,10), (2,20), (3,30).
- **Steps:**
  1. Call `serial_find_by(&2)`, `serial_find_by(&4)`, and
     `serial_find_by_and_get(&3)`.
  2. Call `serial_find_by_ordering(|r| r.k.cmp(&1))`.
- **Expected result:** The results are `Some(1)`, `None`, the record (3,30),
  and `Some(0)`.

### `BBT-READSRCH-TC-006`

- **Preconditions:** `s` of the previous search case.
- **Steps:**
  1. Call `serial_find_and_get(&7)` and `serial_find_and_get(&8)`.
- **Expected result:** The results are `Some(7)` and `None`.

### `BBT-READSRCH-TC-007`

- **Preconditions:** `s`.
- **Steps:**
  1. For every start in `none()`, `of(0)`, `of(4)`, search 1, 5, 9, and 4 with
     `serial_find_with_context`. Read the context after each search.
- **Expected result:** The results are `Some(0)`, `Some(2)`, `Some(4)`, and
  `None` for every start. The context holds `Some(0)`, `Some(2)`, `Some(4)`,
  and `Some(1)`.

### `BBT-READSRCH-TC-008`

- **Preconditions:** `let f = vec![1.0_f64, f64::NAN, 3.0];`
- **Steps:**
  1. Call `f.serial_find(&f64::NAN)`.
- **Expected result:** It returns an error that downcasts to
  `UndefinedOrdering`. It does not panic.

### `BBT-READSRCH-TC-009`

- **Preconditions:** A backend written for the test: it holds `vec![1, 3, 5]`,
  has a `Cell<u32>` counting its reads, and its `serial_get` fails with
  `anyhow!("disk")` for index 1. Its iterator calls `serial_get` for each
  index.
- **Steps:**
  1. Implement the three required methods only.
  2. Call `serial_get(0)`, `serial_find(&3)`, and collect the iterator item by
     item.
  3. Read the counter.
- **Expected result:** It compiles without implementing another method. The
  first call returns 1. The search returns an error whose text contains `disk`,
  because the only record equal to 3 cannot be read. The iterator yields
  `Ok(1)`, then an error containing `disk`. The counter is greater than 0.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-READSRCH-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-READSRCH-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-READSRCH-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-READSRCH-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-READSRCH-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-READSRCH-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-READSRCH-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-READSRCH-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-READSRCH-TC-009` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Reading from files through `StructFile`, and the exact text of the errors.
