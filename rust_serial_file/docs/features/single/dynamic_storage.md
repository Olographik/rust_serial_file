---
type: feature
short_name: DYNSTO
status: done
road_maps: []
verified_commit: 432d32f
---

# Dynamic Storage

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.4
- **Short description:** Store variable-length byte values and strings in a
  companion blob file, referenced from fixed-width struct-file rows by `BlobRef
  { offset, len }`, with free-space reuse and an explicit compaction
  (defragmentation) function.

## Table of contents

- [Overview](#overview)
- [Revisions](#revisions)
- [Goals and scope](#goals-and-scope)
- [Assumptions and dependencies](#assumptions-and-dependencies)
- [Requirements](#requirements)
- [Public API](#public-api)
- [Errors and failure behavior](#errors-and-failure-behavior)
- [Safety and security](#safety-and-security)
- [Compatibility](#compatibility)
- [Performance and resource use](#performance-and-resource-use)
- [Phases](#phases)
  - [Phase planning and reflection](#phase-planning-and-reflection)
  - [Current implementation checklist](#current-implementation-checklist)
- [Testing and acceptance criteria](#testing-and-acceptance-criteria)
- [Code coverage](#code-coverage)
- [Out of scope](#out-of-scope)

## Overview

`StructFile` rows are fixed-width (`SerializedStruct::SIZE`), which keeps
indexing and binary search simple, but cannot hold strings or other
variable-length values. This document adds a **blob file**: a companion file
holding variable-length byte values. A row stores a `BlobRef { offset, len }`
(12 bytes, defined in the `serialized_struct` crate, `F-SSCRATE-FR-008`) that
points to its value in the blob file.

When a value grows beyond the space it was given, it is written to a new
place (a free block if one fits, else appended), and the old place becomes
free. Free blocks are tracked so they can be reused, and a compaction
function rewrites the blob file without holes and updates every `BlobRef` in
the rows.

Design decisions, approved by Olographik:

- Dynamic values are updated rarely; most are written once.
- A blob file belongs to exactly one struct file. Access to both goes through
  one owner: the `FileAtlas`, or a single paired file object.
- Only byte values and UTF-8 strings are in scope. Dynamic structures (a
  variable-length encoding of user structs) are on hold.
- Keeping the struct file and the blob file consistent with each other
  (write order, sync points) is the responsibility of the user of the files.
  The library provides the primitives and documents a safe order; it adds no
  journal or transaction.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|
| 0.2 | 2026-11-25 | Olographik | Planning reflection: `BlobRef` as offset + length and the error on a leftover `.compact` file confirmed by the owner; capacity rounding remains open. No requirement changed. |
| 0.3 | 2026-11-25 | Olographik | Implemented (`F-DYNSTO-P-001` to `F-DYNSTO-P-006`). Modified `F-DYNSTO-FR-006` (stats fields), `F-DYNSTO-FR-008` (one copy per reference), `F-DYNSTO-FR-010` (`StructBlobFile` API: views returned in a `Result`), `F-DYNSTO-FR-011` (guard accessors), `F-DYNSTO-FR-012` (adds `compact_blob`, new files stay OS-locked), `F-DYNSTO-DS-005` (the in-memory index covers every block). Added `F-DYNSTO-FR-015` (`FileMetadata::path`), `F-DYNSTO-FR-016` (compaction steps and recovery messages). Test `F-DYNSTO-T-014` redefined; tests `F-DYNSTO-T-015` to `F-DYNSTO-T-024` added. Public API, performance, reflection, results and coverage updated. |
| 0.4 | 2026-12-23 | `Olographik` | No behavior changed. Moved from `rust_serial_file/doc/requirements/file/dynamic_storage.md` and converted to the feature document format: YAML header, unique IDs (`DYN-RSF-FR-…` became `F-DYNSTO-FR-…`, likewise `DS`; `DYN-RSF-RS-…` became `F-DYNSTO-LP-…`; `P-…` and `T-…` became `F-DYNSTO-P-…` and `F-DYNSTO-T-…`). Statements about the workspace that were no longer true were corrected. All tests and the coverage were run again. |

## Goals and scope

### Goals

- Store, read, replace and free variable-length byte values and strings.
- Reuse freed space; never move a value that was not asked to move, except
  during compaction.
- Defragment on demand, updating the rows' `BlobRef`s.
- Open a struct file and its blob file together through `FileAtlas` or a
  paired type, under one lock.

### Scope

- New `src/file/blob_file.rs` (`BlobFile`), new
  `src/file/struct_blob_file.rs` (paired type and compaction), changes to
  `src/file/file_lock.rs` and `src/file/file_atlas.rs` for the pairing.
- `BlobRef` itself is specified in the `serialized_struct` crate.
- Unchanged: `StructFile`, `FileMetadata` and existing files without a blob
  file.

## Assumptions and dependencies

- Depends on the `serialized_struct` crate extraction (`BlobRef`) and on the
  sync work ([file_sync.md](file_sync.md)) for `sync_data` / `sync_all`.
- No new crate dependency.
- One process owns the files at a time (enforced by the `FileAtlas` OS lock,
  as for struct files).
- A single value is at most `u32::MAX` bytes (4 GiB − 1).
- Edition 2024.

## Requirements

### Functional requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-DYNSTO-FR-001` | `BlobFile::open_or_create(path)` shall open or create a blob file, validate its header, and rebuild the free-space index by scanning block headers. | 0.1 |
| `F-DYNSTO-FR-002` | `write(&mut self, bytes) -> Result<BlobRef>` shall store a value in the best-fitting free block whose capacity is at least `bytes.len()`, or append a new block when none fits, and return its `BlobRef`. An empty value returns `BlobRef::EMPTY` without storage. | 0.1 |
| `F-DYNSTO-FR-003` | `read(&self, r: BlobRef) -> Result<Vec<u8>>` and `read_into(&self, r, buf: &mut [u8])` shall return the `r.len` bytes of the value. `read_string` shall return a `String` and fail on invalid UTF-8. | 0.1 |
| `F-DYNSTO-FR-004` | `update(&mut self, r: BlobRef, bytes) -> Result<BlobRef>` shall overwrite in place when the block capacity is at least `bytes.len()`; otherwise write to a new block (`F-DYNSTO-FR-002`) and then free the old block. The caller stores the returned `BlobRef` in its row. | 0.1 |
| `F-DYNSTO-FR-005` | `free(&mut self, r: BlobRef)` shall mark the block free and merge it with adjacent free blocks. A free block at the end of the file shall be removed by truncating the file. Freeing `BlobRef::EMPTY` is a no-op. | 0.1 |
| `F-DYNSTO-FR-006` | `stats(&self) -> BlobStats` shall report the file length, the number of live blocks and their payload capacity (`live_bytes`), the number of free blocks and the bytes they take headers included (`free_bytes`), and the largest free block's capacity, so the caller can decide when to compact. | 0.3 |
| `F-DYNSTO-FR-007` | A trait `BlobFields` shall let a record expose its `BlobRef` fields: `fn blob_refs_mut(&mut self, f: &mut dyn FnMut(&mut BlobRef))`. It is implemented by hand for now (see Out of scope for a derive). | 0.1 |
| `F-DYNSTO-FR-008` | `compact` shall rewrite the blob file of a struct file with rows `T: SerializedStruct + BlobFields`: copy every value referenced by the rows, in row order, into a new blob file without holes, update and rewrite each row's `BlobRef`s, then replace the old files. Each reference gets its own copy (two rows sharing a value get two copies). Unreferenced blocks (leaks) are dropped. | 0.3 |
| `F-DYNSTO-FR-009` | Compaction shall write the new blob file to `<blob path>.compact`, keep the previous files until the struct file and the blob file are both updated and synced, then rename. If a `.compact` file exists when a blob file is opened, the open shall fail with an error naming it, so the user decides how to recover. | 0.1 |
| `F-DYNSTO-FR-010` | `StructBlobFile<T>` shall own the struct file and its `BlobFile` together, opened from two paths, with `rows()`, `blob()`, `parts()` (read-only view + `&BlobFile`) and `parts_mut()` (writable view + `&mut BlobFile`), the views returned in a `Result`; `compact`, `sync_data` and `sync_all` (syncing the blob file first, then the struct file), and `into_parts`. | 0.3 |
| `F-DYNSTO-FR-011` | `FileLock` shall be able to hold an optional `BlobFile` with its `FileMetadata`, under the same `RwLock` (`FileLock::with_blob`). `FileReadGuard::blob` and `FileWriteGuard::blob` give `&BlobFile`, `FileWriteGuard::parts_mut` gives the metadata and `&mut BlobFile` at once, and `FileLock::into_parts` returns both. | 0.3 |
| `F-DYNSTO-FR-012` | `FileAtlas` shall provide `open_struct_with_blob::<T>(key, path, blob_path, data_offset)`, which opens and OS-locks both files, `with_struct_blob_read` / `with_struct_blob_write` closures that give a typed view and the `BlobFile`, and `compact_blob::<T>(key)`, which compacts under the write guard and keeps the new files OS-locked. Opening fails if either file is already locked; an entry without a blob file is reported as an error. | 0.3 |
| `F-DYNSTO-FR-013` | `BlobFile` shall provide `sync_data` and `sync_all` with the semantics of [file_sync.md](file_sync.md). | 0.1 |
| `F-DYNSTO-FR-014` | `read`, `update` and `free` shall check that `r` designates the start of a live block with capacity `>= r.len`, and return an error otherwise, instead of reading or corrupting another value. | 0.1 |
| `F-DYNSTO-FR-015` | `FileMetadata` shall remember the path it was opened from (`FileMetadata::path`, set by `open_or_create` and by `FileAtlas`), so compaction can locate the struct file. `BlobFile::path` does the same for blob files. | 0.3 |
| `F-DYNSTO-FR-016` | Compaction shall write and sync `<path>.compact` and `<blob path>.compact` first, remove them if that fails (the originals untouched), then close the old files and rename the struct file, then the blob file. A failed rename shall return an error saying which state the files are in and how to finish or undo it. Compaction needs both paths and fails if a `.compact` file already exists. | 0.3 |

### Data and serialization

| ID | Requirement | Revision |
|---|---|---|
| `F-DYNSTO-DS-001` | File header (16 bytes): magic `RSFBLOB1` (8 bytes), format version `u16`, reserved `u16` and `u32` set to zero. All integers little-endian. | 0.1 |
| `F-DYNSTO-DS-002` | Each block: an 8-byte header `state: u32` (`1` = live, `0` = free) and `capacity: u32` (payload bytes), followed by `capacity` payload bytes. Blocks are contiguous from offset 16 to the end of the file. | 0.1 |
| `F-DYNSTO-DS-003` | `BlobRef.offset` is the file offset of the block **payload** (block header at `offset − 8`); `BlobRef.len` is the value length (`len <= capacity`). The value length is stored only in the row; the block header holds only state and capacity. | 0.1 |
| `F-DYNSTO-DS-004` | New block capacity is `len` rounded up to a multiple of 8, giving small in-place growth room and keeping headers 8-byte aligned. A free block larger than needed by at least 16 bytes is split; otherwise the whole block is used. | 0.1 |
| `F-DYNSTO-DS-005` | The block index is in memory only and rebuilt on open from the block headers; it is never persisted, so it cannot disagree with the file. It holds every block (live and free) by header offset, so a reference is validated against real block starts, and the free blocks by capacity for best fit. | 0.3 |
| `F-DYNSTO-DS-006` | Opening fails with an error on a bad magic, an unknown version, or a block header running past the end of the file. Trailing bytes shorter than a block header are reported as an error, not ignored. | 0.1 |

### Language and platform requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-DYNSTO-LP-001` | Reads take `&self` (positioned reads, like `FileMetadata`); writes, updates, frees, compaction and sync take `&mut self`. `BlobFile` is `Send + Sync`. | 0.1 |
| `F-DYNSTO-LP-002` | All fallible operations return `anyhow::Result`; buffers are allocated with `try_reserve` and allocation failure is an error. | 0.1 |
| `F-DYNSTO-LP-003` | No `unsafe` code. | 0.1 |
| `F-DYNSTO-LP-004` | Existing `FileLock` and `FileAtlas` APIs keep their signatures; the blob pairing is additive. | 0.1 |

## Public API

```rust
// serialized_struct crate (see serialized_struct_crate.md)
pub struct BlobRef { pub offset: u64, pub len: u32 }

// rust_serial_file::file::blob_file
pub use serialized_struct::BlobRef;
pub const FILE_HEADER_LEN: u64 = 16;
pub const BLOCK_HEADER_LEN: u64 = 8;
pub fn compact_path(path: &Path) -> PathBuf;          // "<path>.compact"

pub struct BlobFile { /* file, path, len, block index */ }
pub struct BlobStats {
    pub file_len: u64, pub live_blocks: usize, pub live_bytes: u64,
    pub free_blocks: usize, pub free_bytes: u64, pub largest_free_block: u32,
}

impl BlobFile {
    pub fn open_or_create(path: impl AsRef<Path>) -> Result<Self>;
    pub fn new(file: File) -> Result<Self>;            // writes the header if empty
    pub fn path(&self) -> Option<&Path>;
    pub fn write(&mut self, bytes: &[u8]) -> Result<BlobRef>;
    pub fn write_str(&mut self, s: &str) -> Result<BlobRef>;
    pub fn read(&self, r: BlobRef) -> Result<Vec<u8>>;
    pub fn read_into(&self, r: BlobRef, buf: &mut [u8]) -> Result<()>;
    pub fn read_string(&self, r: BlobRef) -> Result<String>;
    pub fn update(&mut self, r: BlobRef, bytes: &[u8]) -> Result<BlobRef>;
    pub fn free(&mut self, r: BlobRef) -> Result<()>;
    pub fn stats(&self) -> BlobStats;
    pub fn sync_data(&mut self) -> Result<()>;
    pub fn sync_all(&mut self) -> Result<()>;
}

pub trait BlobFields {
    fn blob_refs_mut(&mut self, f: &mut dyn FnMut(&mut BlobRef));
}

// rust_serial_file::file::struct_blob_file
pub struct StructBlobFile<T: SerializedStruct> { /* FileMetadata + BlobFile */ }
impl<T: SerializedStruct> StructBlobFile<T> {
    pub fn open_or_create(path: impl AsRef<Path>, blob_path: impl AsRef<Path>, data_offset: u64) -> Result<Self>;
    pub fn rows(&self) -> Result<StructReadOnlyFile<'_, T>>;
    pub fn blob(&self) -> &BlobFile;
    pub fn parts(&self) -> Result<(StructReadOnlyFile<'_, T>, &BlobFile)>;
    pub fn parts_mut(&mut self) -> Result<(StructWriteFile<'_, T>, &mut BlobFile)>;
    pub fn sync_data(&mut self) -> Result<()>;
    pub fn sync_all(&mut self) -> Result<()>;
    pub fn into_parts(self) -> (FileMetadata, BlobFile);
}
impl<T: SerializedStruct + BlobFields> StructBlobFile<T> {
    pub fn compact(&mut self) -> Result<BlobStats>;
}

// FileMetadata, FileLock and guard additions
impl FileMetadata { pub fn path(&self) -> Option<&Path>; }
impl FileLock {
    pub fn with_blob(metadata: FileMetadata, blob: BlobFile) -> Self;
    pub fn into_parts(self) -> Result<(FileMetadata, Option<BlobFile>)>;
}
impl FileReadGuard<'_> { pub fn blob(&self) -> Option<&BlobFile>; }
impl FileWriteGuard<'_> {
    pub fn blob(&self) -> Option<&BlobFile>;
    pub fn parts_mut(&mut self) -> (&mut FileMetadata, Option<&mut BlobFile>);
}

// FileAtlas additions
impl<K: Hash + Eq> FileAtlas<K> {
    pub fn open_struct_with_blob<T: SerializedStruct>(&self, key: K, path: impl AsRef<Path>,
        blob_path: impl AsRef<Path>, data_offset: u64) -> Result<Arc<FileLock>>;
    pub fn with_struct_blob_write<T, Q, R>(&self, key: &Q,
        f: impl FnOnce(&mut StructWriteFile<'_, T>, &mut BlobFile) -> Result<R>) -> Result<R>;
    pub fn with_struct_blob_read<T, Q, R>(&self, key: &Q,
        f: impl FnOnce(&StructReadOnlyFile<'_, T>, &BlobFile) -> Result<R>) -> Result<R>;
    pub fn compact_blob<T: SerializedStruct + BlobFields, Q>(&self, key: &Q) -> Result<BlobStats>;
}
```

Recommended write order, documented for users (consistency is their
responsibility):

1. `blob.write` / `blob.update` → new `BlobRef`.
2. `blob.sync_data()`.
3. Write the row with the new `BlobRef`, then `struct_file.sync_data()`.
4. Only then `blob.free(old)` if the value moved (`update` does this itself;
   users wanting the strict order use `write` + `free`).

With this order a crash can leak space (recovered by `compact`) but never
leave a row pointing to garbage.

## Errors and failure behavior

- Invalid `BlobRef` (not a live block start, `len > capacity`, beyond end):
  error, nothing read or written (`F-DYNSTO-FR-014`).
- Corrupt file on open: error (`F-DYNSTO-DS-006`).
- Leftover `.compact` file on open: error naming it (`F-DYNSTO-FR-009`).
- Value larger than `u32::MAX` bytes: error.
- Invalid UTF-8 in `read_string`: error; `read` still returns the bytes.
- Compaction failure before the renames: the original files are untouched
  and the `.compact` file is removed when possible; the error is returned.
- No error is converted into success; `Drop` performs no I/O.

## Safety and security

- None: no `unsafe` code is allowed.
- Blob files and `BlobRef`s may come from untrusted sources (for example rows
  received from the browser): every `BlobRef` is validated against the block
  headers before use, and lengths come from validated headers, so a crafted
  reference cannot read outside a value or cause a huge allocation beyond
  `u32::MAX`.

## Compatibility

- Additive: existing struct files, `StructFile`, `FileLock` and `FileAtlas`
  APIs are unchanged.
- The blob file format is versioned (`F-DYNSTO-DS-001`) so dynamic structures
  can be added later without breaking files.
- Adding a `BlobRef` field to an existing record type changes its `SIZE`;
  migrating such files is the user's job.

## Performance and resource use

- `read`: one positioned read of the payload; the reference is validated
  against the in-memory block index, without reading the header.
- `write`/`update`: `O(log n)` in the free-index size plus the write.
- Open: one sequential scan of block headers, `O(number of blocks)` seeks. As
  updates are rare, the number of blocks is close to the number of values;
  acceptable for the target sizes. A persisted index is out of scope.
- `compact`: reads every live value once and rewrites the struct file; needs
  up to twice the blob file size on disk during the operation.
- Memory: the block index holds one entry per block (live or free) and one
  more per free block; about 50 bytes per stored value. As values are
  rarely updated, this is roughly proportional to the number of values.

## Phases

### Phase planning and reflection

| Phase ID | Phase and implementation steps | Dependencies | Completion criteria |
|---|---|---|---|
| `F-DYNSTO-P-001` | **Blob file core:** header, block format, open with scan, append-only `write`, `read`, `read_string`, validation of `BlobRef`, `sync`. | [serialized_struct_crate.md](../../../../serialized_struct/docs/features/single/serialized_struct_crate.md) `F-SSCRATE-P-003` (`BlobRef`), [file_sync.md](file_sync.md) `F-FSYNC-P-001`. | `F-DYNSTO-T-001` to `F-DYNSTO-T-005` pass. |
| `F-DYNSTO-P-002` | **Free space:** `free` with merging and tail truncation, best-fit reuse with splitting, `update` in place or move, `stats`. | `F-DYNSTO-P-001` | `F-DYNSTO-T-006` to `F-DYNSTO-T-009` pass. |
| `F-DYNSTO-P-003` | **Pairing and compaction:** `BlobFields`, `StructBlobFile`, `compact` with `.compact` file and renames, leftover detection. | `F-DYNSTO-P-002` | `F-DYNSTO-T-010` to `F-DYNSTO-T-012` pass. |
| `F-DYNSTO-P-004` | **Atlas integration:** optional `BlobFile` in `FileLock`, `FileAtlas::open_struct_with_blob`, closures, `compact_blob`. | `F-DYNSTO-P-003` | `F-DYNSTO-T-013`, `F-DYNSTO-T-014` pass; existing atlas and lock tests pass. |
| `F-DYNSTO-P-005` | **Coverage:** run the tests with coverage for the touched files only and record the results in [Code coverage](#code-coverage). | `F-DYNSTO-P-001` to `F-DYNSTO-P-004` | Coverage is measured for every touched file, the results are recorded, and any uncovered code is justified. |
| `F-DYNSTO-P-006` | **Documentation:** update this document, [file_lock.md](file_lock.md), [file_atlas.md](file_atlas.md), and the code comments of the touched files (including the recommended write order). | `F-DYNSTO-P-005` | The document matches the implemented behavior and test results; public items in the touched files have up-to-date doc comments. |

### Current implementation checklist

- [x] `F-DYNSTO-P-001` — Blob file core — Done
- [x] `F-DYNSTO-P-002` — Free space reuse and update — Done
- [x] `F-DYNSTO-P-003` — StructBlobFile and compaction — Done
- [x] `F-DYNSTO-P-004` — FileAtlas and FileLock integration — Done
- [x] `F-DYNSTO-P-005` — Coverage of touched files — Done
- [x] `F-DYNSTO-P-006` — Documentation update — Done

**Planning reflection (complete before implementation):**

- `F-DYNSTO-P-001` alone is already usable (append-only storage, enough since
  updates are rare); `F-DYNSTO-P-002` adds reuse; `F-DYNSTO-P-003` needs both a
  row type and a blob file; `F-DYNSTO-P-004` only wires the existing pieces
  into the lock and atlas.
- This work starts after the `serialized_struct` crate extraction and the
  file sync work, which it depends on.
- Risks: compaction touches two files and cannot be atomic across them; the
  `.compact` file plus keeping the old files until both are synced limits
  the damage, and recovery is left to the user. Adding an optional
  `BlobFile` to `FileLock` must not change the existing guard API.
- Confirmed by Olographik (2026-11-25): `BlobRef` = offset + length
  (12 bytes) instead of start + end pointers; error (not automatic recovery)
  on a leftover `.compact` file.
- Capacity rounding to 8 bytes (`F-DYNSTO-DS-004`) was implemented as
  specified with the approval of the document; it is a single constant
  (`CAPACITY_ALIGN`) if another value is preferred.

**Implementation reflection (update as work progresses):**

- Implemented on 2026-11-25. `F-DYNSTO-P-001` and `F-DYNSTO-P-002` were done
  together (the free list is part of `BlobFile` itself); no phase was added or
  reordered.
- **Validation needs every block.** A crafted offset inside a payload whose
  bytes look like a header would pass a check that only reads the header, so
  the in-memory index keeps every block start (`F-DYNSTO-DS-005` modified).
  Reads then need no header read.
- **Index updated after the I/O.** `free` and the reuse of a free block
  compute the result first, write the file, and only then change the index,
  so a failed write does not leave the index out of step with the file.
- **Windows renames.** Compaction closes the old files before renaming the
  new ones over them, because replacing an open file is not reliable on
  Windows. The handles then point to the new files (opened from the
  `.compact` paths and renamed while open, which Rust's default share mode
  allows). This was only run on Linux here; it should be checked once on
  Windows.
- **Paths.** Compaction needs both paths, so `FileMetadata` and `BlobFile`
  now remember the path they were opened from (`F-DYNSTO-FR-015`).
  `StructBlobFile` stores the struct file as `FileMetadata` and builds typed
  views on demand; this is why `parts`/`parts_mut` return a `Result`
  (`F-DYNSTO-FR-010` modified).
- **No new `FileAtlasError` variant.** A missing blob file is reported with
  a plain error: adding a variant would break exhaustive matches downstream.
- **Tests that were wrong.** The first compaction test updated the notes
  right after moving the names; the notes reused the freed blocks, so no hole
  was left (free-space reuse working). A width-mismatch test assumed a
  struct file records its row width, which it does not; it was dropped.

## Testing and acceptance criteria

### Tests

No black-box test has been written for this feature: it was completed before
black-box tests became part of the project workflow, and it is verified by the
tests below. One is required before the behavior of this feature changes
again.

| Test ID | Requirement IDs | Description | Success requirements |
|---|---|---|---|
| `F-DYNSTO-T-001` | `F-DYNSTO-FR-001`, `F-DYNSTO-DS-001` | Create a blob file, check the header bytes, reopen. | Header matches; reopen succeeds with no blocks. |
| `F-DYNSTO-T-002` | `F-DYNSTO-FR-002`, `F-DYNSTO-FR-003`, `F-DYNSTO-DS-002`, `F-DYNSTO-DS-003`, `F-DYNSTO-DS-004` | Write several values (including empty and non-multiple-of-8 lengths), read them back, reopen and read again. | Values equal; block headers and capacities as specified; empty value is `BlobRef::EMPTY`. |
| `F-DYNSTO-T-003` | `F-DYNSTO-FR-003` | `write_str` / `read_string`, and `read_string` on invalid UTF-8 bytes. | Round trip equal; invalid UTF-8 returns an error. |
| `F-DYNSTO-T-004` | `F-DYNSTO-FR-014` | Read/update/free with a `BlobRef` in the middle of a block, beyond the end, on a free block, with `len > capacity`. | Each returns an error; file unchanged. |
| `F-DYNSTO-T-005` | `F-DYNSTO-DS-006` | Open files with bad magic, unknown version, truncated block, trailing partial header. | Each open returns an error. |
| `F-DYNSTO-T-006` | `F-DYNSTO-FR-005` | Free middle blocks in various orders; free the last block. | Adjacent free blocks merged; file truncated when the tail is free. |
| `F-DYNSTO-T-007` | `F-DYNSTO-FR-002`, `F-DYNSTO-DS-004` | After frees, write values that fit exactly, fit with split, fit without split. | Best-fitting block reused; split only when the remainder is at least 16 bytes. |
| `F-DYNSTO-T-008` | `F-DYNSTO-FR-004` | `update` with a smaller, same-capacity, and larger value. | In place when it fits (same `offset`); moved otherwise and old block free. |
| `F-DYNSTO-T-009` | `F-DYNSTO-FR-006`, `F-DYNSTO-DS-005` | `stats` after a scripted sequence, then reopen and compare `stats`. | Values match the expected numbers; same after reopen. |
| `F-DYNSTO-T-010` | `F-DYNSTO-FR-007`, `F-DYNSTO-FR-008`, `F-DYNSTO-FR-010` | `StructBlobFile` with a record holding two `BlobRef`s; fragment it, leak a block, `compact`. | All rows read the same values; no free bytes; leaked block gone; file length equals the sum of live block sizes plus header. |
| `F-DYNSTO-T-011` | `F-DYNSTO-FR-009` | Leave a `.compact` file next to a blob file and open. | Open fails with an error naming the file. |
| `F-DYNSTO-T-012` | `F-DYNSTO-FR-010`, `F-DYNSTO-FR-013` | `sync_data` on `StructBlobFile` and reopen both files. | Rows and values readable after reopen. |
| `F-DYNSTO-T-013` | `F-DYNSTO-FR-011`, `F-DYNSTO-FR-012`, `F-DYNSTO-LP-004`, `F-DYNSTO-FR-015` | Open through `FileAtlas::open_struct_with_blob`, write and read with the closures from several threads; open the same paths twice. | Data consistent; second open fails as locked; existing atlas tests unchanged. |
| `F-DYNSTO-T-014` | `F-DYNSTO-FR-012` | `FileAtlas::compact_blob` with fragmented values, a reader started while the write guard is held, then writes after compaction and a reopen. | The reader sees the state entirely before or after; no free block is left; values unchanged; the new files are OS-locked and no `.compact` file is left; later writes persist. |
| `F-DYNSTO-T-015` | `F-DYNSTO-FR-005` | A file with two adjacent free blocks before a live block; free the live block. | Every free block at the end is dropped; the file is back to its header. |
| `F-DYNSTO-T-016` | `F-DYNSTO-FR-009`, `F-DYNSTO-FR-003` | A leftover `<blob>.compact` file; a directory as path; a wrong-size `read_into` buffer. | Each is an error naming the cause. |
| `F-DYNSTO-T-017` | `F-DYNSTO-FR-008`, `F-DYNSTO-FR-010` | Compact a struct file with a 4-byte metadata prefix, then write and reopen. | The prefix is kept; writes after compaction persist. |
| `F-DYNSTO-T-018` | `F-DYNSTO-FR-016` | Compact with a row referencing a missing value. | Error saying the originals are unchanged; files byte-identical; no `.compact` file left; handles still usable. |
| `F-DYNSTO-T-019` | `F-DYNSTO-FR-016` | (Unix) the struct file path is replaced by a directory, then compact. | Error says to delete both `.compact` files; both exist. |
| `F-DYNSTO-T-020` | `F-DYNSTO-FR-016` | (Unix) the blob file path is replaced by a directory, then compact. | Error says the struct file is already compacted; only the blob `.compact` file exists. |
| `F-DYNSTO-T-021` | `F-DYNSTO-FR-016` | Compact handles that were not opened from paths. | Error naming the missing path. |
| `F-DYNSTO-T-022` | `F-DYNSTO-FR-011`, `F-DYNSTO-FR-012` | Atlas errors: entry without blob file, missing key, wrong record type, leftover `.compact` of either path, unopenable path, invalid blob file, poisoned entry; guard accessors and `into_inner` on a hand-built `FileLock`. | Each is reported; nothing is inserted on a failed open and the first file is unlocked. |
| `F-DYNSTO-T-023` | `F-DYNSTO-FR-010` | Doc example of `StructBlobFile`. | Compiles and runs. |
| `F-DYNSTO-T-024` | `F-DYNSTO-LP-001` | Compile-time check that `BlobFile` and `StructBlobFile` are `Send + Sync`. | Compiles. |

#### Test location

| Test ID | File | Test name |
|---|---|---|
| `F-DYNSTO-T-001` | `rust_serial_file/tests/blob_file.rs` | `creates_and_reopens_header` |
| `F-DYNSTO-T-002` | `rust_serial_file/tests/blob_file.rs` | `writes_and_reads_values` |
| `F-DYNSTO-T-003` | `rust_serial_file/tests/blob_file.rs` | `reads_strings` |
| `F-DYNSTO-T-004` | `rust_serial_file/tests/blob_file.rs` | `rejects_invalid_refs` |
| `F-DYNSTO-T-005` | `rust_serial_file/tests/blob_file.rs` | `rejects_corrupt_files` |
| `F-DYNSTO-T-006` | `rust_serial_file/tests/blob_file.rs` | `frees_and_merges_blocks` |
| `F-DYNSTO-T-007` | `rust_serial_file/tests/blob_file.rs` | `reuses_best_fit_block` |
| `F-DYNSTO-T-008` | `rust_serial_file/tests/blob_file.rs` | `updates_in_place_or_moves` |
| `F-DYNSTO-T-009` | `rust_serial_file/tests/blob_file.rs` | `stats_survive_reopen` |
| `F-DYNSTO-T-010` | `rust_serial_file/tests/struct_blob_file.rs` | `compacts_and_updates_rows` |
| `F-DYNSTO-T-011` | `rust_serial_file/tests/struct_blob_file.rs` | `refuses_leftover_compact_file` |
| `F-DYNSTO-T-012` | `rust_serial_file/tests/struct_blob_file.rs` | `sync_and_reopen` |
| `F-DYNSTO-T-013` | `rust_serial_file/tests/file_atlas.rs` | `with_blob::atlas_struct_with_blob` |
| `F-DYNSTO-T-014` | `rust_serial_file/tests/file_atlas.rs` | `with_blob::atlas_compact_blob` |
| `F-DYNSTO-T-015` | `rust_serial_file/tests/blob_file.rs` | `freeing_drops_every_free_block_at_the_end` |
| `F-DYNSTO-T-016` | `rust_serial_file/tests/blob_file.rs` | `refuses_leftover_compaction_and_bad_sizes` |
| `F-DYNSTO-T-017` | `rust_serial_file/tests/struct_blob_file.rs` | `compaction_keeps_the_metadata_prefix_and_handles_still_work` |
| `F-DYNSTO-T-018` | `rust_serial_file/tests/struct_blob_file.rs` | `failed_compaction_leaves_files_unchanged` |
| `F-DYNSTO-T-019` | `rust_serial_file/tests/struct_blob_file.rs` | `reports_a_failed_struct_file_rename` |
| `F-DYNSTO-T-020` | `rust_serial_file/tests/struct_blob_file.rs` | `reports_a_failed_blob_file_rename` |
| `F-DYNSTO-T-021` | `rust_serial_file/src/file/struct_blob_file.rs` (unit test) | `compaction_needs_paths` |
| `F-DYNSTO-T-022` | `rust_serial_file/tests/file_atlas.rs` | `with_blob::atlas_blob_errors` |
| `F-DYNSTO-T-023` | `rust_serial_file/src/file/struct_blob_file.rs` (doc test) | `StructBlobFile` example |
| `F-DYNSTO-T-024` | `rust_serial_file/tests/blob_file.rs` | `blob_types_are_send_and_sync` |

#### Test results

| Test ID | Date of run | Git hash | Status |
|---|---|---|---|
| `F-DYNSTO-T-001` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-002` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-003` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-004` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-005` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-006` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-007` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-008` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-009` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-010` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-011` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-012` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-013` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-014` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-015` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-016` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-017` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-018` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-019` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-020` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-021` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-022` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-023` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-DYNSTO-T-024` | 2026-12-23 | `fa301de` | ✅ Success |

#### Notes

- Latest run (2026-12-23, `fa301de`): `cargo llvm-cov --all-targets` and `cargo
  test --doc` in `rust_serial_file/`. All 242 tests of the crate passed.
- Command: `cargo test` in `rust_serial_file/` (240 tests including doc
  tests, all pass); `rust_python_file` `cargo test` (7) still passes.
  `cargo fmt --check` and `cargo clippy --all-targets` are clean.
- Several tests check exact file bytes and offsets (header bytes, block
  headers, payload positions), not only round trips, so the format of
  `F-DYNSTO-DS-001` to `F-DYNSTO-DS-004` is pinned.
- `F-DYNSTO-T-013` runs four writer threads on one atlas entry;
  `F-DYNSTO-T-014` starts a reader while the write guard is held and lets it
  race with the compaction, so it checks either order rather than one.
- `F-DYNSTO-T-019` and `F-DYNSTO-T-020` are `#[cfg(unix)]`: they replace an
  open file's path with a directory, which Windows does not allow. On Windows
  they are skipped.

#### Warning notes

- None.

### Acceptance criteria

1. Strings and byte values can be stored, read, updated and freed through a
   `BlobRef` in a struct-file row.
2. Freed space is reused, and `compact` removes all holes and leaks while
   keeping every row's value.
3. A struct file and its blob file can be opened and used together through
   `FileAtlas` or `StructBlobFile`.
4. Existing behavior is unchanged; `cargo fmt`, `cargo clippy`, build and
   tests pass.

## Code coverage

### Current coverage results

- **Tool and command:** `cargo llvm-cov --all-targets --summary-only`
  (`cargo-llvm-cov` 0.9.2) in `rust_serial_file/`. Branch coverage is `N/A`
  because it needs a nightly compiler.
- **Date of run:** 2026-12-23
- **Git hash:** `fa301de`

| File name | Function coverage | Line coverage | Region coverage | Branch coverage |
|---|---|---|---|---|
| `rust_serial_file/src/file/blob_file.rs` | 100.00% (36/36) | 100.00% (369/369) | 95.65% (637/666) | N/A |
| `rust_serial_file/src/file/file_atlas.rs` | 95.35% (41/43) | 98.33% (294/299) | 91.00% (364/400) | N/A |
| `rust_serial_file/src/file/file_lock.rs` | 100.00% (29/29) | 100.00% (135/135) | 98.45% (191/194) | N/A |
| `rust_serial_file/src/file/file_metadata.rs` | 93.33% (42/45) | 95.20% (397/417) | 85.07% (678/797) | N/A |
| `rust_serial_file/src/file/struct_blob_file.rs` | 91.30% (21/23) | 98.42% (187/190) | 90.21% (295/327) | N/A |

### Coverage notes

Branch coverage is `N/A` for every file (needs a nightly toolchain).

- **`rust_serial_file/src/file/blob_file.rs`:** all lines and functions
  covered. The 29 missed regions are `?` error paths that cannot be
  triggered portably: file metadata, header and payload I/O errors,
  allocation failures, and `u32`/`u64` conversions and overflows that the
  earlier checks make impossible.
- **`rust_serial_file/src/file/file_atlas.rs`:** new code: the `?` of the
  two `T::SIZE` conversions, the `FileMetadata::new` error after a successful
  open (line 590), and the OS lock failing with an error other than
  `WouldBlock` (lines 580-581, also used by `open_or_create`). Older code:
  the `?` after `write!` in `FileAtlasSyncError`'s `Display` (line 111) and
  error paths of the existing `with_*` methods. The count varies by one line
  between runs because `F-DYNSTO-T-014`'s reader may run before or after the
  compaction.
- **`rust_serial_file/src/file/file_lock.rs`:** all lines covered; the 3
  missed regions are older (`FileSnapshot::capture` and
  `FileWriteGuard::new` failing to read the file length).
- **`rust_serial_file/src/file/file_metadata.rs`:** the new `path`,
  `set_path` and the `open_or_create` change are covered; the gaps are the
  older ones listed in [file_sync.md](file_sync.md).
- **`rust_serial_file/src/file/struct_blob_file.rs`:** line 276, the `?` of
  `FileMetadata::new` on the just-created `.compact` file, cannot fail on a
  healthy file system. The 2 missed functions and the other missed regions
  are the error closures and `?` paths of creating, locking, reading and
  syncing the new files, and the overflow of the metadata prefix size.

## Out of scope

- **Dynamic structures** (variable-length encoding of user structs, nested
  `BlobRef`s): on hold, needs a separate design reflection. Decision:
  Olographik.
- Sharing one blob file between several struct files.
- Crash consistency across the struct file and the blob file (journal,
  transactions): the user's responsibility.
- Automatic compaction on open or on a fragmentation threshold: the user
  calls `compact` based on `stats`. Could be added as an open option later.
- A `#[derive(BlobFields)]` macro; to consider once the trait is stable.
- Persisting the free-space index to speed up opening very large blob files.
