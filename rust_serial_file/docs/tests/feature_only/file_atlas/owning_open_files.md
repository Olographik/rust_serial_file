---
type: test
short_name: OWNFILES
status: done
features:
  - ../../../features/single/file_atlas.md
verified_commit: cb52a4e
---

# Owning the open files of an application

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.2
- **Short description:** The atlas opens each file once under a key, keeps
  other processes out, and gives safe access from every thread.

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

Two programs writing to one file at the same time would corrupt it. The atlas
must prevent this and never give up a file that is in use.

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

// rust_serial_file::file::file_atlas
impl<K: Hash + Eq> FileAtlas<K> {
    pub fn new() -> Self;
    pub fn open_or_create(&self, key: K, path: impl AsRef<Path>, element_size: u64, data_offset: u64)
        -> Result<Arc<FileLock>>;
    pub fn open_struct<T: SerializedStruct>(&self, key: K, path: impl AsRef<Path>, data_offset: u64)
        -> Result<Arc<FileLock>>;
    pub fn get<Q>(&self, key: &Q) -> Option<Arc<FileLock>>;    // K: Borrow<Q>, e.g. &str for String
    pub fn contains<Q>(&self, key: &Q) -> bool;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn keys(&self) -> Vec<K>;
    pub fn iter(&self) -> FileAtlasIter<K>;                    // snapshot of (K, Arc<FileLock>)
    pub fn remove<Q>(&self, key: &Q) -> Result<FileLock>;
    pub fn with_read<Q, R>(&self, key: &Q, f: impl FnOnce(&FileMetadata) -> Result<R>) -> Result<R>;
    pub fn with_write<Q, R>(&self, key: &Q, f: impl FnOnce(&mut FileMetadata) -> Result<R>) -> Result<R>;
    pub fn with_struct_read<T, Q, R>(&self, key: &Q,
        f: impl FnOnce(&StructFile<T, FileReadGuard<'_>>) -> Result<R>) -> Result<R>;
    pub fn with_struct_write<T, Q, R>(&self, key: &Q,
        f: impl FnOnce(&mut StructFile<T, FileWriteGuard<'_>>) -> Result<R>) -> Result<R>;
}
// `for (key, handle) in &atlas` and `for (key, handle) in atlas` also work.
pub enum FileAtlasError { KeyAlreadyPresent, KeyNotFound, InUse, FileLocked }
// Returned inside anyhow::Error: error.downcast_ref::<FileAtlasError>().

// FileLock (file::file_lock): read(&self), write(&self) -> Result<guard>,
//   recover(&self) -> Result<Option<PoisonReport>>; guards dereference to FileMetadata
// serial_write(&mut self, value: T) -> Result<()> and
//   serial_get(&self, index: usize) -> Result<T> come from adapter::abstract_serial_write::SerialDataWriter
//   and adapter::abstract_serial_read::SerialDataReader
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
  serialized_struct_derive = { path = "<product>/serialized_struct_derive" }
  ```
- **Data:** Given in each case. Each case uses its own temporary folder when it
  needs files. Unless stated otherwise, letters and digits given as file
  content or rows are ASCII bytes.
- **Cleanup:** Remove the package and the temporary folders.

## Test cases

| ID | Requirement IDs | Behavior verified |
|---|---|---|
| `BBT-OWNFILES-TC-001` | `F-ATLAS-FR-001`, `F-ATLAS-FR-002`, `F-ATLAS-FR-003`, `F-ATLAS-FR-006` | A file is opened once per key. |
| `BBT-OWNFILES-TC-002` | `F-ATLAS-FR-004`, `F-ATLAS-LP-005` | A second opening of the file is refused. |
| `BBT-OWNFILES-TC-003` | `F-ATLAS-FR-004` | Another process is kept out. |
| `BBT-OWNFILES-TC-004` | `F-ATLAS-FR-007`, `F-ATLAS-FR-010` | A file in use is not given up. |
| `BBT-OWNFILES-TC-005` | `F-ATLAS-FR-008` | Closures give scoped access. |
| `BBT-OWNFILES-TC-006` | `F-ATLAS-FR-005`, `F-ATLAS-FR-009` | Typed access checks the row width. |
| `BBT-OWNFILES-TC-007` | `F-ATLAS-FR-011`, `F-ATLAS-LP-002` | Files are independent. |
| `BBT-OWNFILES-TC-008` | `F-ATLAS-FR-012`, `F-ATLAS-FR-013`, `F-ATLAS-FR-015`, `F-ATLAS-LP-008` | Iteration uses a snapshot. |
| `BBT-OWNFILES-TC-009` | `F-ATLAS-FR-014` | Consuming the atlas releases the files. |
| `BBT-OWNFILES-TC-010` | `F-ATLAS-FR-007`, `F-ATLAS-FR-008` | A panic affects one file only. |
| `BBT-OWNFILES-TC-011` | `F-ATLAS-FR-005`, `F-ATLAS-DS-001`, `F-ATLAS-DS-002` | No extra file is created. |
| `BBT-OWNFILES-TC-012` | `F-ATLAS-LP-003` | A panic in a key does not break the atlas. |
| `BBT-OWNFILES-TC-013` | `F-ATLAS-FR-016`, `F-ATLAS-LP-001`, `F-ATLAS-LP-004` | The atlas can be shared, and is not indexable. |

### `BBT-OWNFILES-TC-001`

- **Preconditions:** `FileAtlas::<String>::new()` and a temporary directory.
- **Steps:**
  1. Read `len` and `is_empty`. Open key `a` on `a.bin` with row size 4. Open
     key `a` again on `b.bin`.
  2. Call `get("a")`, `get("z")`, `contains("a")`, `len`, and `keys`.
- **Expected result:** The atlas is empty, then the first open succeeds. The
  second returns `KeyAlreadyPresent` and `b.bin` does not exist. `get("a")`
  returns the same handle as the open (`Arc::ptr_eq`), `get("z")` returns
  `None`, and the others give `true`, 1, and `["a"]`.

### `BBT-OWNFILES-TC-002`

- **Preconditions:** The atlas of the first case, holding `a.bin`.
- **Steps:**
  1. Open `a.bin` in another atlas, under any key.
  2. Open `a.bin` with `std::fs::OpenOptions` and call `File::try_lock`.
- **Expected result:** The atlas returns `FileLocked` at once and stays empty.
  The standard library reports `TryLockError::WouldBlock`.

### `BBT-OWNFILES-TC-003`

- **Preconditions:** A second program that opens the path given as argument
  with a `FileAtlas`, prints `opened` or the error, and exits.
- **Steps:**
  1. Run it on `a.bin` while the atlas of the first case is alive.
  2. Drop the atlas and every handle, and run it again.
- **Expected result:** The first run prints the message of `FileLocked`. The
  second prints `opened`.

### `BBT-OWNFILES-TC-004`

- **Preconditions:** An atlas with key `a`, and one handle kept from `get`.
- **Steps:**
  1. `remove("a")`; `contains("a")`. Drop the handle and `remove("a")` again.
     `remove("a")` once more.
  2. While the returned `FileLock` is alive, open the path in another atlas;
     drop it and try again.
- **Expected result:** The results are the error `InUse`, `true`, a `FileLock`,
  and the error `KeyNotFound`. The other atlas gets `FileLocked`, then
  succeeds.

### `BBT-OWNFILES-TC-005`

- **Preconditions:** An atlas with key `a`, row size 4.
- **Steps:**
  1. `with_write("a", ..)` appends a row; `with_read("a", ..)` returns the
     count; `with_read("a", |_| Err(anyhow!("mine")))`; `with_read("z", ..)`.
- **Expected result:** The count is 1. The third call returns an error
  containing `mine`. The last returns `KeyNotFound`. A later `with_write` still
  works.

### `BBT-OWNFILES-TC-006`

- **Preconditions:** An atlas where key `r` is opened with
  `open_struct::<Rec>(.., 0)` and key `a` with row size 4.
- **Steps:**
  1. `with_struct_write::<Rec, _, _>("r", ..)` appends a record and
     `with_struct_read` reads it.
  2. `with_struct_read::<Rec, _, _>("a", ..)` with a closure that sets a flag.
- **Expected result:** The record is read back. The last call returns an error
  and the flag is not set.

### `BBT-OWNFILES-TC-007`

- **Preconditions:** An atlas with keys `a` and `b`, shared with `Arc`.
- **Steps:**
  1. Hold a write guard on `a`. From another thread, write to `b`, open key
     `c`, and call `get("a")` and `len()`; report on a channel.
- **Expected result:** The report arrives within 5 s and `len()` is 3.

### `BBT-OWNFILES-TC-008`

- **Preconditions:** An atlas with keys `a` and `b`.
- **Steps:**
  1. Create `iter()`. Open key `c`. Call `remove("a")`. Collect the keys of the
     iterator.
  2. Drop everything collected and call `remove("a")`.
- **Expected result:** The first removal returns `InUse`. `iter().len()` is 2
  before any item is taken. The iterator yields `a` and `b` only, in any order.
  The last removal succeeds.

### `BBT-OWNFILES-TC-009`

- **Preconditions:** An atlas with keys `a` and `b`, without other handles.
- **Steps:**
  1. Loop with `for (key, handle) in atlas` and drop each handle. Open both
     paths in a new atlas.
- **Expected result:** Two entries are visited and both paths can be opened.

### `BBT-OWNFILES-TC-010`

- **Preconditions:** An atlas with keys `a` and `b`, in an `Arc`.
- **Steps:**
  1. Panic in a thread inside `with_write("a", ..)`, and join it. Call
     `with_read` on `a` and on `b`.
  2. Call `get("a")`, `recover()` on the handle, and `with_read("a", ..)`.
- **Expected result:** The access to `a` returns an error containing
  `poisoned`; the access to `b` succeeds. `recover` returns `Some`, and `a` is
  then accessible.

### `BBT-OWNFILES-TC-011`

- **Preconditions:** A file `old.bin` containing 8 bytes.
- **Steps:**
  1. Open it with row size 4 and an invalid second file with
     `open_or_create("x", "zero.bin", 0, 0)`. Drop the atlas.
  2. List the directory and read `old.bin`.
- **Expected result:** The second open returns an error. The directory contains
  only `old.bin`, with its original bytes.

### `BBT-OWNFILES-TC-012`

- **Preconditions:** A key type `K(u32)` whose `Hash` panics for the value 13
  and otherwise hashes the number. An atlas in an `Arc`, with the key `K(1)`.
- **Steps:**
  1. In a thread, call `open_or_create(K(13), ..)`, and join it.
  2. Call `get(&K(1))`, `len()`, and `open_or_create(K(2), ..)`.
- **Expected result:** The thread has panicked. The later calls succeed and
  `len()` is 1 before the last one.

### `BBT-OWNFILES-TC-013`

- **Preconditions:** Two separate binary targets.
- **Steps:**
  1. Compile `fn f<T: Send + Sync>() {}` called with `FileAtlas<String>`, and
     `atlas.get("a")` on a `FileAtlas<String>`.
  2. Compile `let x = &atlas["a"];` on a `FileAtlas<String>`.
- **Expected result:** The first compiles. The second does not, because the
  type cannot be indexed.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-OWNFILES-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-009` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-010` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-011` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-012` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-OWNFILES-TC-013` | 2026-12-23 | `cb52a4e` | ✅ Passed |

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

- File systems without file locking, and blob files, which have their own test.
