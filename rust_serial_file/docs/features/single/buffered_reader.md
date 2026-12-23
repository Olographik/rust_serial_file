---
type: feature
short_name: BUFRD
status: done
road_maps: []
verified_commit: 432d32f
---

# Buffered Reader

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.3
- **Short description:** Define a buffered, read-only row reader that wraps
  `FileMetadata` and provides indexed and iterator access to raw byte rows.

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

Specify a buffered, read-only view over a file-backed collection of fixed-size
rows. `BufferedReader` borrows a `FileMetadata`, using its row layout
and block-read operations to load consecutive rows into an in-memory cache.
Requests that fall within the cached range are served from memory; requests
outside it refill the cache from the file.

Rows are opaque byte sequences rather than values of a generic record type.
Direct row access returns a slice borrowed from the cache. The reader also
provides a standard iterator yielding owned `Vec<u8>` rows, a custom iterator
that fills a caller-provided row buffer, and a lending iterator that returns
slices into the cache.

The reader snapshots the logical row count at construction. It only needs an
immutable borrow of `FileMetadata`, so multiple independent readers can use
the same metadata concurrently. The caller retains ownership and must
coordinate writes or structural changes through other handles or processes.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|
| 0.2 | 2026-11-08 | `Olographik` | Row reads through a shared `FileMetadata` borrow. Modified: `F-BUFRD-LP-002`. Added: `F-BUFRD-LP-011`. |
| 0.3 | 2026-12-23 | `Olographik` | No behavior changed. Moved from `rust_serial_file/doc/requirements/file/buffered_reader.md` and converted to the feature document format: YAML header, unique IDs (`RSF-BR-FR-…` became `F-BUFRD-FR-…`, likewise `DS`; `RSF-BR-RS-…` became `F-BUFRD-LP-…`; `P-…` and `T-…` became `F-BUFRD-P-…` and `F-BUFRD-T-…`), Revision column, separate test tables, and closing phases. Statements about the workspace that were no longer true were corrected. All tests and the coverage were run again. The lifetimes in the Public API and the missing `is_empty` were corrected. |

## Goals and scope

### Goals

- Borrow a caller-owned `FileMetadata` instance without exposing its file
  handle.
- Provide direct indexed reads of opaque fixed-size byte rows.
- Reuse a contiguous row cache for random and sequential row access.
- Refill the cache using `FileMetadata` block reads rather than one file read
  per requested row.
- Provide caller-configurable cache capacity and a sensible default.
- Provide indexed reads and three iterator styles with explicit bounds and
  observable storage errors.
- Provide a caller-buffer row read path to avoid allocating a row `Vec`.
- Allow independent readers to share an immutable `FileMetadata` borrow.

### Scope

- Specify the buffered reader type, cache semantics, constructors, and
  read-only methods.
- Specify buffer refill, cache hits, row-index validation, and iterator
  behavior.
- Specify direct row access, full/ranged owned-row iteration, and
  full/ranged caller-buffer iteration.
- Reuse `FileMetadata` for row layout, row count, and contiguous file reads.
- Borrow `FileMetadata` immutably so separate readers can perform concurrent
  read-only operations without contention on the file cursor.
- Leave file creation, metadata interpretation, and row mutation to
  `FileMetadata` or other components.

## Assumptions and dependencies

- `FileMetadata` owns the underlying `std::fs::File` and provides
  `element_size()`, `element_count()`, and `read_rows(start, buffer)`.
- The row width comes from `FileMetadata`; the reader does not interpret row
  contents or require a Rust record type.
- The default cache target is 64 KiB. It is converted to a whole-row
  capacity, with capacity clamped to at least one row even when one row
  exceeds 64 KiB.
- An explicit cache capacity is expressed as a positive number of rows.
- The reader snapshots `FileMetadata::element_count()` when constructed.
  Changes made through another file handle or process while the reader is
  alive are unsupported; the caller is responsible for coordinating them.
  Cached data and snapshot length are not refreshed.
- `FileMetadata` row reads use positioned I/O and shared borrows. Each
  `BufferedReader` still has its own mutable cache and is not shared
  concurrently; separate readers can be used concurrently while writes and
  structural mutations are externally excluded.
- Existing project Rust edition, MSRV, dependencies, and lint policies apply.

## Requirements

### Functional requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-BUFRD-FR-001` | The component shall provide a public `BufferedReader` that borrows a caller-owned `FileMetadata` and reads its fixed-size rows without modifying the file. | 0.1 |
| `F-BUFRD-FR-002` | The reader shall provide indexed row reads that return a slice borrowed from its cache without interpreting row contents or allocating an output vector. | 0.1 |
| `F-BUFRD-FR-003` | The reader shall provide a caller-buffer method to read a row into a mutable slice without allocating an output row. | 0.1 |
| `F-BUFRD-FR-004` | The reader shall load a contiguous range of rows into its cache on a cache miss and serve subsequent requests for rows in that range from the cache. | 0.1 |
| `F-BUFRD-FR-005` | The reader shall support a default cache capacity based on a 64 KiB target and a constructor that accepts an explicit positive row capacity. | 0.1 |
| `F-BUFRD-FR-006` | The reader shall provide standard full and ranged iterators that yield owned byte rows in ascending index order. | 0.1 |
| `F-BUFRD-FR-007` | The reader shall report out-of-range row access as an error and shall not perform a cache refill for that request. | 0.1 |
| `F-BUFRD-FR-008` | The reader shall keep its `FileMetadata`, cache storage, and cache bounds private and shall not expose mutable access to the wrapped metadata. | 0.1 |
| `F-BUFRD-FR-009` | The reader shall obtain row layout and file reads through `FileMetadata`; it shall not access or clone the underlying file handle directly. | 0.1 |
| `F-BUFRD-FR-010` | The reader shall provide custom full and ranged iterators whose `next_into` method fills a caller-provided row buffer. | 0.1 |
| `F-BUFRD-FR-011` | The file module shall expose the owned-row, caller-buffer, and cache-slice iterator types returned by `BufferedReader`. | 0.1 |
| `F-BUFRD-FR-012` | The reader shall provide full and ranged lending iterators whose `next` method returns a borrowed slice of the next row in the internal cache. | 0.1 |
| `F-BUFRD-FR-013` | The reader shall provide `reset_capacity(row_capacity)` to change its cache capacity at runtime; a changed capacity shall resize the existing cache and invalidate its contents, while setting the current capacity shall be a no-op. | 0.1 |

### Data and serialization

| ID | Requirement | Revision |
|---|---|---|
| `F-BUFRD-DS-001` | A row is exactly `FileMetadata::element_size()` opaque bytes; rows are indexed from zero and retain their file order. | 0.1 |
| `F-BUFRD-DS-002` | The reader shall capture the logical row count during construction. Its `len()` and all row bounds shall use that snapshot for the lifetime of the reader. | 0.1 |
| `F-BUFRD-DS-003` | The cache shall contain a contiguous row interval described by its first row index and row count. A refill for row `i` shall begin at `(i / capacity) * capacity`. Cache capacity and byte-length arithmetic shall be checked for overflow. | 0.1 |
| `F-BUFRD-DS-004` | A refill shall load no more than the configured capacity and shall stop at the captured logical row count. The final cache interval may be shorter than its capacity. | 0.1 |
| `F-BUFRD-DS-005` | A failed cache refill shall be returned to the caller and shall not publish a partially filled cache as valid data. | 0.1 |
| `F-BUFRD-DS-006` | External file changes after construction are outside the consistency contract. The component shall not detect or reconcile them; the caller is responsible for coordinating access through other handles or processes. | 0.1 |
| `F-BUFRD-DS-007` | `reset_capacity` shall change only cache capacity and contents; it shall not change the captured row count or access the file. When the capacity changes, the next row read shall refill using the new capacity; setting the current capacity shall leave the existing cache valid. | 0.1 |

### Language and platform requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-BUFRD-LP-001` | `BufferedReader` shall be a concrete, non-generic type. | 0.1 |
| `F-BUFRD-LP-002` | The reader shall borrow `FileMetadata` immutably for its lifetime, shall not own or implement `Clone` for it, and shall not internally synchronize access. | 0.2 |
| `F-BUFRD-LP-003` | Construction and cache allocation shall be fallible and report errors through `anyhow::Result`; allocation failure shall not panic or be converted to success. | 0.1 |
| `F-BUFRD-LP-004` | The reader shall expose its captured row count as `u64` without performing fallible file I/O. | 0.1 |
| `F-BUFRD-LP-005` | Iterator items shall be `anyhow::Result<Vec<u8>>`; the iterator shall visit its captured range in ascending order and report per-row read errors as `Err` items. | 0.1 |
| `F-BUFRD-LP-006` | The caller-buffer read method shall require a buffer exactly equal to the configured row width and shall not allocate an output vector. | 0.1 |
| `F-BUFRD-LP-007` | An explicit cache capacity of zero rows shall be rejected before allocating the cache. | 0.1 |
| `F-BUFRD-LP-008` | The custom iterator's `next_into` method shall fill an exact-width caller buffer and return `anyhow::Result<bool>`, where `false` indicates exhaustion. | 0.1 |
| `F-BUFRD-LP-009` | The lending iterator shall expose `next(&mut self) -> Option<anyhow::Result<&[u8]>>`; a successful row slice borrows the reader's cache and remains valid only until the iterator is mutably accessed again. | 0.1 |
| `F-BUFRD-LP-010` | `reset_capacity` shall reject zero capacity and return an error if resizing cache storage fails; on failure, the prior capacity and cache shall remain unchanged. | 0.1 |
| `F-BUFRD-LP-011` | `BufferedReader` shall borrow `FileMetadata` immutably, allowing multiple independent buffered readers to coexist and perform reads concurrently; it shall not add synchronization for writes or mutations. | 0.2 |

## Public API

The required public type is `BufferedReader`, exported from
`rust_serial_file::file`.

The public signatures are:

```rust
pub struct BufferedReader<'a> { /* private fields */ }
pub struct BufferedRows<'reader, 'metadata> { /* private fields */ }
pub struct BufferedRowIter<'reader, 'metadata> { /* private fields */ }
pub struct BufferedRowSliceIter<'reader, 'metadata> { /* private fields */ }

impl<'a> BufferedReader<'a> {
    pub fn new(metadata: &'a FileMetadata) -> anyhow::Result<Self>;

    pub fn with_capacity(
        metadata: &'a FileMetadata,
        row_capacity: usize,
    ) -> anyhow::Result<Self>;

    pub fn reset_capacity(&mut self, row_capacity: usize) -> anyhow::Result<()>;

    pub fn len(&self) -> u64;

    pub fn is_empty(&self) -> bool;

    pub fn read_row(
        &mut self,
        index: u64,
    ) -> anyhow::Result<&[u8]>;

    pub fn read_row_into(
        &mut self,
        index: u64,
        data: &mut [u8],
    ) -> anyhow::Result<()>;

    pub fn iter_rows(&mut self) -> BufferedRowIter<'_, 'a>;

    pub fn iter_rows_range(
        &mut self,
        start: u64,
        count: u64,
    ) -> anyhow::Result<BufferedRowIter<'_, 'a>>;

    pub fn rows(&mut self) -> BufferedRows<'_, 'a>;

    pub fn rows_range(
        &mut self,
        start: u64,
        count: u64,
    ) -> anyhow::Result<BufferedRows<'_, 'a>>;

    pub fn iter_row_slices(&mut self) -> BufferedRowSliceIter<'_, 'a>;

    pub fn iter_row_slices_range(
        &mut self,
        start: u64,
        count: u64,
    ) -> anyhow::Result<BufferedRowSliceIter<'_, 'a>>;
}

impl BufferedRowIter<'_, '_> {
    pub fn next_into(&mut self, data: &mut [u8]) -> anyhow::Result<bool>;
}

impl BufferedRowSliceIter<'_, '_> {
    pub fn next(&mut self) -> Option<anyhow::Result<&[u8]>>;
}

impl Iterator for BufferedRows<'_, '_> {
    type Item = anyhow::Result<Vec<u8>>;
}
```

- `new` shall use the default cache capacity: at least one row, targeting
  64 KiB of row data.
- `with_capacity` shall interpret `row_capacity` as rows, not bytes.
- `reset_capacity` shall accept a positive capacity in rows. If the requested
  capacity differs, it shall resize the existing cache, invalidate cached
  rows, and use the new capacity on the next read. If the requested capacity
  is unchanged, it shall be a no-op and retain the current cache.
- `reset_capacity` shall not alter the row-count snapshot or underlying file.
  If the new capacity is zero or cache resizing fails, it shall return an
  error and leave the prior capacity and cache usable.
- `read_row_into` shall reuse the cache and copy the requested row to the
  exact-width caller buffer.
- `len` shall return the row-count snapshot taken during construction.
- `read_row` shall return a slice of exactly one row borrowed from the
  internal cache. The returned slice is valid only until the reader is
  mutably accessed again.
- `iter_rows` and `iter_rows_range` shall return custom iterators that fill a
  caller-provided reusable buffer. The ranged constructor shall validate the
  range against the captured row count.
- `rows` and `rows_range` shall return standard iterators with owned row
  values. The ranged constructor shall validate the range against the
  captured row count, and row read failures shall be yielded as `Err` items.
- `iter_row_slices` and `iter_row_slices_range` shall return lending
  iterators. Each successful `next` returns a slice of exactly one row from
  the internal cache; the caller must stop using the slice before calling
  `next` again. The ranged constructor shall validate its range against the
  captured row count.
- A lending iterator shall use `None` for exhaustion, `Some(Ok(row))` for a
  successful row, and `Some(Err(error))` for a failed cache refill. After a
  refill error it shall be exhausted.
- All iterator styles shall visit their captured ranges in ascending index
  order and stop after the final row. An empty range yields no rows.
- `BufferedReader` shall not expose file mutation methods or access to the
  borrowed `FileMetadata`.

## Errors and failure behavior

- Construction shall return an error if querying the initial row count fails,
  if cache sizing arithmetic overflows, or if allocating cache storage fails.
- Construction with zero explicit row capacity shall return an error.
- `reset_capacity(0)` shall return an error without changing the existing
  capacity or cache. Cache-size arithmetic and row-capacity conversion shall
  be validated before resizing; row refills shall use the validated capacity.
- A cache allocation or resize error during `reset_capacity` shall be
  observable and leave the prior capacity and cache usable.
- Row reads shall return an error for an index greater than or equal to the
  captured length.
- `read_row_into` shall return an error if the supplied buffer does not
  exactly match the configured row width.
- Errors from `FileMetadata::read_rows` shall be propagated. Failed refills
  shall not be reported as successful reads or expose partially loaded bytes.
- `read_row` shall not allocate an output row. Cache refill allocation and
  file-read failures shall be reported.
- Custom iterator reads shall return errors directly from `next_into`;
  standard and lending iterator reads shall yield errors as `Err` items and
  then become exhausted.
- Ranged iterator construction shall return an error for an overflowing range
  or a range extending beyond the captured row count.
- The reader shall not silently return zero-filled or stale data after a
  failed file read.
- A custom iterator shall return `Ok(false)` after exhaustion without reading
  from the file or requiring a row buffer.
- A lending iterator shall return `None` after exhaustion. Its returned row
  slice shall not outlive the mutable borrow of the iterator, preventing a
  cache refill while a caller still uses that slice.
- This component performs no file writes, so it has no persistence or
  rollback behavior.

## Safety and security

- No `unsafe` code is required or permitted unless separately justified and
  reviewed.
- File bytes are opaque input. The reader shall validate indices, buffer
  widths, and allocation arithmetic before accessing cached data.
- The reader does not deserialize rows into types, validate application-level
  contents, or treat file bytes as trusted.
- Cached bytes remain in memory until replaced or the reader is dropped.
  Secure zeroization is not required by this component.
- The reader does not synchronize access to the borrowed `FileMetadata` or
  underlying file. Separate readers can safely perform read-only access
  concurrently through the cursor-independent `FileMetadata` read API. The
  caller must exclude writes and structural mutations, including through
  other handles and processes.

## Compatibility

- The implementation shall use the existing `FileMetadata` API for layout and
  block reads and shall not change `FileMetadata` behavior.
- The reader API shall remain a file-specific row reader and shall not depend
  on collection search or mutation traits.
- The byte layout and row order remain exactly those defined by
  `FileMetadata`; no on-disk format or metadata changes are introduced.
- Cache capacity affects performance and memory use only, not the values or
  ordering returned by the reader.
- No migration of existing files is required.

## Performance and resource use

- The reader shall keep at most one cache window, containing no more than the
  configured number of rows.
- A cache miss shall use one contiguous `FileMetadata::read_rows` operation
  for the selected window; a cache hit shall not perform file I/O.
- The default cache byte target is 64 KiB. When the row width exceeds this
  target, the cache contains one row. Explicit capacity may use more or less
  memory than the default.
- `read_row` and the lending iterator return borrowed cache slices without
  allocating output rows. Each successful standard iterator item allocates
  an owned row. The custom iterator fills the caller's reusable buffer
  without allocating an output row.
- `read_row_into` and custom iterator reads copy from the internal cache into
  the caller's buffer. Lending iterator reads do not copy row data out of the
  cache.
- `reset_capacity` resizes the existing cache storage. A changed capacity
  invalidates cached contents and the next read incurs a cache refill; an
  unchanged capacity does not resize or invalidate the cache.
- All iterator styles shall reuse the cache across adjacent rows and shall
  not cause a separate file read for every row when multiple rows fit in a
  refill.
- The reader provides no synchronization against writes through other file
  handles or processes. The caller must prevent those writes and structural
  mutations from overlapping reader access.

## Phases

### Phase planning and reflection

| Phase ID | Phase and implementation steps | Dependencies | Completion criteria |
|---|---|---|---|
| `F-BUFRD-P-001` | Confirm the `BufferedReader` API, cache sizing and refill rules, row-count snapshot, and error behavior. | None. | This requirement defines all public behavior, boundaries, dependencies, and observable failures needed for implementation. |
| `F-BUFRD-P-002` | Implement `BufferedReader`, cache management and reset, caller-buffer reads, direct row access, and all iterator styles. | `F-BUFRD-P-001`. | The implementation borrows `FileMetadata`, uses contiguous block reads on cache misses, invalidates the cache on successful capacity reset, and propagates errors. |
| `F-BUFRD-P-003` | Add unit and integration tests for cache behavior, capacities, row boundaries, iteration, and failures; run project validation. | `F-BUFRD-P-002`. | All deterministic requirements have tests, relevant test suites pass, and formatting and lint checks pass. |
| `F-BUFRD-P-004` | **Coverage:** run the tests with coverage for the touched files and record the results in [Code coverage](#code-coverage). | `F-BUFRD-P-001` to `F-BUFRD-P-003` | Every touched file is measured, and uncovered code is justified. |
| `F-BUFRD-P-005` | **Documentation:** update this document, and the documentation and comments of the touched files. | `F-BUFRD-P-004` | The document matches the implemented behavior and the test results. |

### Current implementation checklist

- [x] `F-BUFRD-P-001` — Specify buffered reader contract — Done
- [x] `F-BUFRD-P-002` — Implement buffered reader — Done
- [x] `F-BUFRD-P-003` — Test and validate buffered reader — Done
- [x] `F-BUFRD-P-004` — Coverage of touched files — Done
- [x] `F-BUFRD-P-005` — Documentation update — Done

**Planning reflection (complete before implementation):**

- `F-BUFRD-P-001` settles the behavioral contract before cache implementation.
- `F-BUFRD-P-002` uses `FileMetadata::read_rows` for cache misses and keeps
  cache validity separate from allocated storage so failed refills cannot
  expose partially loaded data.
- `F-BUFRD-P-003` exercises cache behavior through observable reads and values,
  rather than coupling tests to private field layout. The integration tests and
  full crate test suite pass; formatting and lint validation also pass.
- The main risks are handling row widths that exceed the default cache target
  and ensuring failed refills never expose partially loaded data.

**Implementation reflection (update as work progresses):**

- The lending iterator borrows the reader cache for each returned row, so it
  cannot implement the standard `Iterator` trait; its required `next` method
  is provided directly. `BufferedReader` now uses a shared `FileMetadata`
  borrow, so independent readers can safely use the positioned block-read API
  concurrently while retaining separate mutable caches.
- Revision 0.3: `F-BUFRD-P-004` and `F-BUFRD-P-005` were added when this
  document was converted to the current format, and completed on `fa301de`.

## Testing and acceptance criteria

### Tests

No black-box test has been written for this feature: it was completed before
black-box tests became part of the project workflow, and it is verified by the
tests below. One is required before the behavior of this feature changes
again.

| Test ID | Requirement IDs | Description | Success requirements |
|---|---|---|---|
| `F-BUFRD-T-001` | `F-BUFRD-FR-001`, `F-BUFRD-LP-001`, `F-BUFRD-LP-002` | Construct a reader from an immutable borrow of `FileMetadata`. | The caller retains the metadata owner, and the reader can use it for the duration of its borrow. |
| `F-BUFRD-T-002` | `F-BUFRD-FR-005`, `F-BUFRD-LP-007` | Construct with zero explicit row capacity. | Construction returns an error without allocating or panicking. |
| `F-BUFRD-T-003` | `F-BUFRD-FR-002`, `F-BUFRD-DS-001`, `F-BUFRD-LP-004` | Query the reader length and read a raw byte row by index. | The length is the captured complete-row count and the returned borrowed slice exactly matches the selected row without an output allocation. |
| `F-BUFRD-T-004` | `F-BUFRD-FR-003`, `F-BUFRD-LP-006` | Read a row into a caller-provided exact-width buffer and try incorrect widths. | An exact-width buffer receives the row without an output allocation; incorrect widths return errors. |
| `F-BUFRD-T-005` | `F-BUFRD-FR-004`, `F-BUFRD-DS-003`, `F-BUFRD-DS-004` | Access rows within a cache window and then access a row outside it. | Cache hits return correct rows; a miss refills the aligned contiguous window, clipped at the snapshot length. |
| `F-BUFRD-T-006` | `F-BUFRD-FR-005` | Construct with the default cache using narrow rows and rows larger than the default byte target. | The default capacity targets 64 KiB, contains at least one row, and handles a row wider than the target with a one-row cache. |
| `F-BUFRD-T-007` | `F-BUFRD-FR-005`, `F-BUFRD-DS-003` | Construct with a valid explicit cache capacity. | Capacity is interpreted in rows and the configured capacity is used for refills. |
| `F-BUFRD-T-008` | `F-BUFRD-FR-007` | Read the row at `len()` and an index beyond it. | Both accesses return errors without changing logical length or exposing cache data as a valid row. |
| `F-BUFRD-T-009` | `F-BUFRD-FR-006`, `F-BUFRD-LP-005` | Iterate all rows using the owned-row `rows()` iterator. | The iterator yields every row in order as `Ok(Vec<u8>)` and then terminates. |
| `F-BUFRD-T-010` | `F-BUFRD-FR-006`, `F-BUFRD-FR-010`, `F-BUFRD-FR-012`, `F-BUFRD-LP-005`, `F-BUFRD-LP-008`, `F-BUFRD-LP-009` | Iterate an empty reader using all three iterator styles. | `rows()` yields no items, `iter_rows().next_into(...)` returns `Ok(false)`, and `iter_row_slices().next()` returns `None`. |
| `F-BUFRD-T-011` | `F-BUFRD-FR-004`, `F-BUFRD-FR-006`, `F-BUFRD-FR-010`, `F-BUFRD-FR-012`, `F-BUFRD-DS-004` | Iterate across multiple cache windows and a final partial window using all three iterator styles. | Each iterator yields every captured row exactly once and cache refills do not skip or duplicate rows. |
| `F-BUFRD-T-012` | `F-BUFRD-DS-002`, `F-BUFRD-DS-006` | Change file length through another handle after reader construction. | `len()` remains the captured count; the caller is responsible for preventing conflicting external access. |
| `F-BUFRD-T-013` | `F-BUFRD-DS-005` | Cause deterministic cache refill failures and exercise owned and lending iterator read errors. | Failed reads return errors, partial cache data is not exposed, and each iterator becomes exhausted after an error. |
| `F-BUFRD-T-014` | `F-BUFRD-LP-003`, `F-BUFRD-DS-003` | Exercise cache sizing and owned-row allocation failures. | Invalid arithmetic and unallocatable requests return errors without panic or success-shaped results. |
| `F-BUFRD-T-015` | `F-BUFRD-FR-010`, `F-BUFRD-LP-008` | Read all rows and a selected range into a reusable caller buffer. | The custom iterator fills each exact-width buffer in order, returns false at exhaustion, and rejects invalid range or buffer sizes. |
| `F-BUFRD-T-016` | `F-BUFRD-FR-006` | Iterate a selected row range with the owned-row iterator. | `rows_range` yields exactly the requested rows in order and rejects invalid or overflowing ranges. |
| `F-BUFRD-T-017` | `F-BUFRD-FR-012`, `F-BUFRD-LP-009` | Iterate full and ranged rows through the lending iterator while reading each returned slice before advancing. | Each slice points to exactly one correct cached row, can be used without an owned row allocation, and is no longer used before the next mutable iterator call. |
| `F-BUFRD-T-018` | `F-BUFRD-FR-013`, `F-BUFRD-DS-007`, `F-BUFRD-LP-010` | Increase and decrease cache capacity after loading rows, reset to the current capacity, then attempt invalid and unallocatable resets. | Changed capacities invalidate the cache and subsequent reads refill correctly; resetting to the current capacity is a no-op. Row count and file bytes remain unchanged. Invalid or unallocatable resets return errors and preserve the existing capacity/cache. |
| `F-BUFRD-T-019` | `F-BUFRD-LP-011` | Construct independent buffered readers over one shared immutable `FileMetadata` reference and read distinct rows concurrently. | Each reader returns its expected row from its independent cache without requiring a mutable borrow of `FileMetadata`. |

#### Test location

| Test ID | File | Test name |
|---|---|---|
| `F-BUFRD-T-001` | `rust_serial_file/tests/buffered_reader.rs` | `constructs_from_borrowed_file_metadata` |
| `F-BUFRD-T-002` | `rust_serial_file/tests/buffered_reader.rs` | `rejects_zero_cache_capacity` |
| `F-BUFRD-T-003` | `rust_serial_file/tests/buffered_reader.rs` | `reads_raw_rows_and_reports_length` |
| `F-BUFRD-T-004` | `rust_serial_file/tests/buffered_reader.rs` | `reads_into_caller_buffer` |
| `F-BUFRD-T-005` | `rust_serial_file/tests/buffered_reader.rs` | `refills_cache_for_misses_and_reuses_hits` |
| `F-BUFRD-T-006` | `rust_serial_file/tests/buffered_reader.rs` | `uses_default_capacity_for_small_and_large_rows` |
| `F-BUFRD-T-007` | `rust_serial_file/tests/buffered_reader.rs` | `uses_explicit_cache_capacity` |
| `F-BUFRD-T-008` | `rust_serial_file/tests/buffered_reader.rs` | `rejects_out_of_range_rows` |
| `F-BUFRD-T-009` | `rust_serial_file/tests/buffered_reader.rs` | `iterates_all_rows_in_order` |
| `F-BUFRD-T-010` | `rust_serial_file/tests/buffered_reader.rs` | `iterates_empty_reader` |
| `F-BUFRD-T-011` | `rust_serial_file/tests/buffered_reader.rs` | `iterates_across_cache_windows` |
| `F-BUFRD-T-012` | `rust_serial_file/tests/buffered_reader.rs` | `keeps_construction_row_count_snapshot` |
| `F-BUFRD-T-013` | `rust_serial_file/tests/buffered_reader.rs` | `propagates_cache_refill_errors_without_reusing_partial_data` |
| `F-BUFRD-T-014` | `rust_serial_file/tests/buffered_reader.rs`; `rust_serial_file/src/file/buffered_reader.rs` | `reports_cache_size_failures`; `reports_owned_row_allocation_overflow` |
| `F-BUFRD-T-015` | `rust_serial_file/tests/buffered_reader.rs` | `iterates_rows_into_reusable_buffer` |
| `F-BUFRD-T-016` | `rust_serial_file/tests/buffered_reader.rs` | `iterates_selected_owned_row_range` |
| `F-BUFRD-T-017` | `rust_serial_file/tests/buffered_reader.rs` | `iterates_rows_as_cache_slices` |
| `F-BUFRD-T-018` | `rust_serial_file/tests/buffered_reader.rs` | `resets_capacity_and_invalidates_cache` |
| `F-BUFRD-T-019` | `rust_serial_file/tests/buffered_reader.rs` | `supports_multiple_readers_from_shared_metadata` |

#### Test results

| Test ID | Date of run | Git hash | Status |
|---|---|---|---|
| `F-BUFRD-T-001` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-002` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-003` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-004` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-005` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-006` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-007` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-008` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-009` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-010` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-011` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-012` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-013` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-014` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-015` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-016` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-017` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-018` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-BUFRD-T-019` | 2026-12-23 | `fa301de` | ✅ Success |

#### Notes

- Latest run (2026-12-23, `fa301de`): `cargo llvm-cov --all-targets` and `cargo
  test --doc` in `rust_serial_file/`. All 242 tests of the crate passed.

#### Warning notes

- None.

### Acceptance criteria

1. `BufferedReader` borrows caller-owned `FileMetadata` and is exported
   through the file module.
2. The reader returns opaque raw rows in file order through indexed reads
   borrowed from its cache, an owned-row `Iterator`, a custom caller-buffer
   iterator, and a lending iterator over cache slices.
3. Cache hits avoid file I/O; cache misses load contiguous row blocks through
   `FileMetadata`.
4. The default cache target is 64 KiB with a minimum capacity of one row, and
   callers may configure a positive row capacity.
5. The reader captures its logical row count at construction; the caller
   coordinates other access to the underlying file for the reader's lifetime.
6. Indexed reads and the lending iterator return borrowed cache slices;
   caller-buffer reads and custom iteration avoid output-vector allocation,
   while the standard iterator yields fallible owned vectors. All public row
   access validates exact width and bounds.
7. `reset_capacity` changes capacity without changing file contents or row
   count and invalidates cached data on success.
8. Storage, arithmetic, and allocation failures remain observable.
9. Deterministic boundary and failure behavior is tested; applicable format,
   lint, build, and test checks pass.

## Code coverage

### Current coverage results

- **Tool and command:** `cargo llvm-cov --all-targets --summary-only`
  (`cargo-llvm-cov` 0.9.2) in `rust_serial_file/`. Branch coverage is `N/A`
  because it needs a nightly compiler.
- **Date of run:** 2026-12-23
- **Git hash:** `fa301de`

| File name | Function coverage | Line coverage | Region coverage | Branch coverage |
|---|---|---|---|---|
| `rust_serial_file/src/file/buffered_reader.rs` | 100.00% (27/27) | 100.00% (233/233) | 96.36% (318/330) | N/A |

### Coverage notes

- **`rust_serial_file/src/file/buffered_reader.rs`:** every line and function
  is covered. The 12 missed regions are error paths of checked conversions and
  arithmetic, which cannot be reached through `FileMetadata`: it rejects
  zero-width rows and stores the width as `u64`. No further plan.

## Out of scope

- Decoding raw rows into generic Rust types or `SerializedStruct` values.
- Writing, appending, inserting, or truncating file rows.
- Changing `FileMetadata` behavior or defining another on-disk format.
- Persisting cache state or reserved capacity across reopen.
- Providing a coherent snapshot in the presence of external file mutation.
- Synchronization or locking for writes and structural mutations. Independent
  read-only `BufferedReader` instances may share `FileMetadata`.
- Multi-window caching, prefetch threads, asynchronous I/O, and configurable
  eviction policies.
