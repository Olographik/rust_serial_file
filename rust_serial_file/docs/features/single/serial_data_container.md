---
type: feature
short_name: SDATA
status: done
road_maps: []
verified_commit: 432d32f
---

# Serial Data Container

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.2
- **Short description:** Define a composed read/write interface for serial
  collections, including sorted insertion and read-modify-write operations.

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

Define `SerialDataContainer<T>` as the combined read/write interface for a
serial collection. It extends `SerialDataReader<T>` and `SerialDataWriter<T>`,
so callers can use the shared read and write operations through one trait.
The collection may be backed by a vector, map, file, SQL database, or another
storage system.

The container adds `serial_auto_insert` from the legacy
`abstract_data_container_old.rs`: it replaces an equal record or inserts a
non-matching record at its sorted position. It also provides operations useful
when a caller needs to combine reading and writing: updating an indexed record
and upserting by a key.

Borrowed mutable access is not part of the backend-neutral container contract.
An optional `SerialDataContainerMut<T>` extension may expose `serial_get_mut`
for backends that can guarantee a stable mutable borrow, such as an in-memory
vector.

All container-specific methods use the `serial_` prefix. Methods inherited
from the reader and writer retain their existing contracts.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|
| 0.2 | 2026-12-23 | `Olographik` | No behavior changed. Moved from `rust_serial_file/doc/requirements/data_container/serial_data_container.md` and converted to the feature document format: YAML header, unique IDs (`RSF-FR-…` became `F-SDATA-FR-…`, likewise `DS`; `RSF-RS-…` became `F-SDATA-LP-…`; `P-…` and `T-…` became `F-SDATA-P-…` and `F-SDATA-T-…`), Revision column, separate test tables, and closing phases. Statements about the workspace that were no longer true were corrected. All tests and the coverage were run again. |

## Goals and scope

### Goals

- Define a public `SerialDataContainer<T>` trait extending both
  `SerialDataReader<T>` and `SerialDataWriter<T>`.
- Add sorted auto-insertion, index-based read-modify-write, and key-based
  upsert operations with clear ordering and failure semantics.
- Keep the combined interface usable by persistent backends that return owned
  records rather than references into storage.
- Specify optional borrowed mutable access separately from the core contract.

### Scope

- Specify the combined trait and its additional operations.
- Reuse reader and writer requirements for all inherited operations rather
  than redefining their semantics.
- Specify a `Vec<T>` implementation as the reference implementation.
- Leave other backends to their own documents. The file backend is
  `StructFile` ([struct_file.md](struct_file.md)); no SQL backend exists.
- Preserve the behavior of the reader and writer traits.

## Assumptions and dependencies

- `SerialDataReader<T>` and `SerialDataWriter<T>` are public traits available
  from the adapter module.
- Reader operations return owned `T` values and writer operations accept
  owned `T` values; the container does not require `T: Clone` globally.
- Reader and writer operations use `anyhow::Result` for observable backend
  failures.
- `SearchContext` is the established type for context-aware reader searches.
- The exact Rust edition and MSRV follow the crate-wide decisions.
- Search-based insertion requires records to be consistently ordered under
  the comparison used for that operation.

## Requirements

### Functional requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-SDATA-FR-001` | The interface shall expose a public `SerialDataContainer<T>` trait that extends `SerialDataReader<T>` and `SerialDataWriter<T>`. | 0.1 |
| `F-SDATA-FR-002` | Every new method introduced by this interface shall use the `serial_` prefix. Inherited methods shall retain their existing names and contracts. | 0.1 |
| `F-SDATA-FR-003` | `serial_auto_insert(value)` shall use the natural `T: PartialOrd<T>` ordering. If an equal record exists, it shall replace that record; otherwise, it shall insert before the first greater record, or append when no greater record exists. | 0.1 |
| `F-SDATA-FR-004` | `serial_auto_insert` shall return `anyhow::Result<()>`, report comparison and backend failures, and not report success when the required read or write fails. | 0.1 |
| `F-SDATA-FR-005` | `serial_update(index, update)` shall read the owned record at `index`, pass it to a fallible update closure, and write the returned replacement to the same index. It shall return `anyhow::Result<()>`. | 0.1 |
| `F-SDATA-FR-006` | `serial_update` shall not invoke the update closure when the initial read fails. If the closure fails, it shall not write a replacement. Backend write failure behavior shall follow the writer's documented partial-failure guarantees. | 0.1 |
| `F-SDATA-FR-007` | `serial_upsert(key, value)` shall use `T: PartialOrd<K>` to find the key's sorted position. It shall replace a record whose comparison is `Equal`, insert before the first record comparing `Greater`, or append if all records compare `Less`. It shall return the index that was inserted or replaced. | 0.1 |
| `F-SDATA-FR-008` | `serial_upsert` shall report read, comparison, and write failures as errors. The supplied value shall be consistent with the key ordering so the collection remains ordered after insertion or replacement. | 0.1 |
| `F-SDATA-FR-009` | Read-modify-write operations shall preserve logical length and order except for the explicitly described insertion behavior of `serial_auto_insert`, `serial_update_by_key`, and `serial_upsert`. | 0.1 |
| `F-SDATA-FR-010` | The core `SerialDataContainer<T>` contract shall not require returning a reference into backend storage. A separate optional `SerialDataContainerMut<T>` extension may provide `serial_get_mut(index) -> anyhow::Result<&mut T>` for backends that can safely support it. | 0.1 |
| `F-SDATA-FR-011` | `serial_get_mut` shall return a distinguishable out-of-range error and shall not be required for file, SQL, or other backends that cannot provide a stable mutable borrow. | 0.1 |
| `F-SDATA-FR-012` | Implementations shall maintain consistency between the reader's logical contents and the writer's mutations; successful writes shall be visible to subsequent reads on the same container. | 0.1 |
| `F-SDATA-FR-013` | `serial_update_by_key(key, update)` shall find the matching record and pass it as `Some(T)` to the one-shot update closure. If no record matches, it shall pass `None` and insert the closure's returned record at the already-discovered sorted position, without performing another search. The returned record shall compare consistently with `key`, and the closure shall be invoked exactly once. | 0.1 |

### Data and serialization

| ID | Requirement | Revision |
|---|---|---|
| `F-SDATA-DS-001` | The container shall be generic over `T` and shall not prescribe a serialization format or require a serialization trait. | 0.1 |
| `F-SDATA-DS-002` | Backends shall preserve their own encoding, record-boundary, and compatibility rules when reading or writing container records. | 0.1 |
| `F-SDATA-DS-003` | An update or upsert shall not silently substitute a different value or report success for a partial or invalid write. | 0.1 |
| `F-SDATA-DS-004` | After a successful `serial_auto_insert` or `serial_upsert`, the collection shall be ordered according to the comparison used by that operation. | 0.1 |

### Language and platform requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-SDATA-LP-001` | The core trait shall extend `SerialDataReader<T> + SerialDataWriter<T>` without adding unnecessary bounds to `T`. | 0.1 |
| `F-SDATA-LP-002` | `serial_update` shall accept a one-shot fallible closure that consumes an owned record and returns an owned replacement, avoiding a requirement for `T: Clone` or a borrowed backend value. | 0.1 |
| `F-SDATA-LP-003` | `serial_auto_insert` shall require `T: PartialOrd<T>` only for that operation. | 0.1 |
| `F-SDATA-LP-004` | `serial_upsert<K>` shall require `T: PartialOrd<K>` only for that operation. | 0.1 |
| `F-SDATA-LP-005` | The optional mutable-access extension shall express the borrow lifetime in its return type and shall only be implemented where the backend can uphold Rust's exclusive-borrow guarantees. | 0.1 |
| `F-SDATA-LP-006` | The traits shall use the crate's established Rust edition and MSRV; this document does not set a separate edition or MSRV. | 0.1 |
| `F-SDATA-LP-007` | `serial_update_by_key` shall require `T: PartialOrd<K>` to locate a key; it shall not require a second ordering comparison or lookup to insert at the discovered position. | 0.1 |

## Public API

The combined trait shall compose the existing reader and writer APIs:

```rust
pub trait SerialDataContainer<T>:
    SerialDataReader<T> + SerialDataWriter<T>
{
    fn serial_auto_insert(&mut self, value: T) -> anyhow::Result<()>
    where
        T: PartialOrd<T>;

    fn serial_update<F>(&mut self, index: usize, update: F) -> anyhow::Result<()>
    where
        F: FnOnce(T) -> anyhow::Result<T>;

    fn serial_update_by_key<K, F>(
        &mut self,
        key: &K,
        update: F,
    ) -> anyhow::Result<()>
    where
        T: PartialOrd<K>,
        F: FnOnce(Option<T>) -> anyhow::Result<T>;

    fn serial_upsert<K>(&mut self, key: &K, value: T) -> anyhow::Result<usize>
    where
        T: PartialOrd<K>;
}
```

Optional mutable access is provided separately:

```rust
pub trait SerialDataContainerMut<T>: SerialDataContainer<T> {
    fn serial_get_mut(&mut self, index: usize) -> anyhow::Result<&mut T>;
}
```

- `serial_auto_insert` follows natural `T` ordering; equal values are
  replacements, not duplicates.
- `serial_update` reads one owned value, applies the closure, then writes its
  replacement at the original index. A successful update does not change the
  collection length.
- `serial_update_by_key` passes the matching owned record as `Some(record)`;
  if no record matches, it passes `None` and inserts the returned value at the
  already-discovered sorted position, avoiding a repeated lookup. The returned
  value must compare consistently with the search key. Existing matches are
  replaced at their matched index.
- `serial_upsert` compares records with the supplied key, replaces an equal
  record, or inserts at the key's sorted position. Its returned index identifies
  the replaced or newly inserted record.
- `serial_get_mut` is not a requirement for implementations of the core
  `SerialDataContainer<T>`.

The exact implementation of binary search and insertion-position discovery
must preserve the comparison semantics of `SerialDataReader<T>`. In
particular, `serial_upsert` must identify the first position at which the key
is not greater than the record and must propagate undefined comparisons.

## Errors and failure behavior

- Reader and writer failures shall retain the errors and semantics established
  by their respective trait contracts.
- `serial_auto_insert` and `serial_upsert` shall surface errors encountered
  while reading, comparing, inserting, or replacing.
- `serial_update_by_key` shall surface search/read, closure, comparison, and
  write failures. A read or closure failure shall not be followed by a write.
- `serial_update` shall surface the indexed read error, closure error, or
  writer error. It shall not call the closure after a read failure or write
  after a closure error.
- An invalid index passed to `serial_update` shall be reported by the reader
  operation; no replacement shall be written.
- Implementations shall document whether a backend failure can occur after
  partial persistent mutation. Errors shall never be converted into
  success-shaped results.
- `serial_get_mut` shall return an error for an invalid index and shall not
  silently return a fabricated mutable value.

## Safety and security

- Safe Rust is sufficient for the required API; `unsafe` is not required.
- An implementation of `SerialDataContainerMut<T>` must uphold exclusive
  mutable-borrow guarantees and prevent invalidation of the returned reference
  while it is live.
- Backends shall validate indexes and storage-derived record boundaries before
  accessing or modifying data.
- Errors and logs shall not expose secrets or sensitive record contents.

## Compatibility

- `SerialDataReader<T>` and `SerialDataWriter<T>` remain independently usable;
  the combined trait composes them without changing their APIs.
- The legacy `SerialDataContainer<T>` in
  `src/adapter/abstract_data_container_old.rs` is a source for the
  `serial_auto_insert` behavior, not a requirement to preserve its infallible
  method signatures.
- Legacy names such as `auto_insert`, `write_at`, and `serial_push` shall not
  be introduced by the new contract; new methods use the `serial_` convention.
- `serial_get_mut` is an optional capability and shall not constrain
  implementations for persistent backends.

## Performance and resource use

- Search-based insertion should use logarithmic comparisons when the backend
  can provide indexed reads efficiently. Storage-specific I/O costs may differ.
- `serial_update` may require a read followed by a write; the interface does
  not guarantee atomicity or transactionality.
- `serial_get_mut` may be more efficient for in-memory collections but is not
  available to every backend.
- No fixed latency, throughput, memory, or durability guarantee is imposed.
  Implementations shall document backend-specific guarantees.

## Phases

### Phase planning and reflection

| Phase ID | Phase and implementation steps | Dependencies | Completion criteria |
|---|---|---|---|
| `F-SDATA-P-001` | Finalize the composed trait API, `serial_auto_insert`, `serial_update`, key-based `serial_upsert`, and optional mutable-access extension. | None. | Signatures, ordering, replacement, and error semantics are unambiguous and consistent with reader/writer contracts. |
| `F-SDATA-P-002` | Add contract and simulated-backend tests for composition, sorted insertion/upsert, index- and key-based update outcomes, ordering failures, and backend failures. | `F-SDATA-P-001`. | Every new behavior and relevant failure case has a test mapped to these requirements. |
| `F-SDATA-P-003` | Implement the combined and optional mutable-access traits for `Vec<T>`, respecting the reader's `T: Clone` bound; verify the generic container contract can also serve a non-`Clone` record backend. | `F-SDATA-P-001`; `F-SDATA-P-002`. | Vector implementation compiles and operations preserve specified values, order, and indexes; a non-`Clone` backend exercises generic update/insertion. |
| `F-SDATA-P-004` | Run focused and crate-level validation, then update test statuses and coverage results. | `F-SDATA-P-002`; `F-SDATA-P-003`. | Tests, formatting, Clippy, and build checks pass; measured coverage scope and results are recorded. |
| `F-SDATA-P-005` | **Coverage:** run the tests with coverage for the touched files and record the results in [Code coverage](#code-coverage). | `F-SDATA-P-001` to `F-SDATA-P-004` | Every touched file is measured, and uncovered code is justified. |
| `F-SDATA-P-006` | **Documentation:** update this document, and the documentation and comments of the touched files. | `F-SDATA-P-005` | The document matches the implemented behavior and the test results. |

### Current implementation checklist

- [x] `F-SDATA-P-001` — Finalize composed container API — Done
- [x] `F-SDATA-P-002` — Implement container contract tests — Done
- [x] `F-SDATA-P-003` — Implement container for Vec<T> — Done
- [x] `F-SDATA-P-004` — Validate container implementation — Done; focused and
  crate tests, formatting, Clippy, whitespace checks, and focused coverage
  passed.
- [x] `F-SDATA-P-005` — Coverage of touched files — Done
- [x] `F-SDATA-P-006` — Documentation update — Done

**Planning reflection (complete before implementation):**

- Composition keeps the established read and write contracts as independent,
  reusable traits. Container-specific behavior is limited to operations that
  combine reads and writes.
- Tests precede the vector implementation so behavior, especially sorted
  replacement versus insertion, is established independently of one backend.
- Borrowed mutable access is separated because it cannot be guaranteed by
  file and SQL backends that return owned records.
- `serial_update` and key-based `serial_upsert` need particular review:
  backend failures can interrupt multi-step operations, and upsert must
  preserve ordering under the selected comparison.

**Implementation reflection (update as work progresses):**

- `SerialDataContainer<T>` composes the current reader and writer traits and
  provides sorted auto-insertion, owned read-modify-write, and keyed upsert.
- The `Vec<T>` implementation inherits the reader's `T: Clone` bound. A
  separate non-`Clone` backend test confirms the combined trait methods do not
  add a `Clone` requirement of their own.
- `SerialDataContainerMut<T>` is implemented for vectors, while remaining
  optional for other backends.
- `serial_update_by_key` was added to update a matching record or pass `None`
  to the closure and insert its result when the key is absent. The insertion
  uses the key-search result directly, avoiding a second lookup.
- At the end of the implementation, all 14 container tests and all 35 crate
  tests passed. Formatting,
  Clippy with warnings denied, and `git diff --check` pass.
- Revision 0.2: `F-SDATA-P-005` and `F-SDATA-P-006` were added when this
  document was converted to the current format, and completed on `fa301de`.

## Testing and acceptance criteria

### Tests

No black-box test has been written for this feature: it was completed before
black-box tests became part of the project workflow, and it is verified by the
tests below. One is required before the behavior of this feature changes
again.

| Test ID | Requirement IDs | Description | Success requirements |
|---|---|---|---|
| `F-SDATA-T-001` | `F-SDATA-FR-001`, `F-SDATA-LP-001` | Verify a generic caller can use both reader and writer methods through `SerialDataContainer<T>`. | The combined trait exposes inherited operations and preserves their established behavior. |
| `F-SDATA-T-002` | `F-SDATA-FR-003`, `F-SDATA-FR-004`, `F-SDATA-DS-004` | Auto-insert values into an empty, sorted, and unsorted-position vector, including a duplicate. | New values are inserted in order; an equal value replaces the existing record. |
| `F-SDATA-T-003` | `F-SDATA-FR-003`, `F-SDATA-FR-004` | Exercise undefined comparison and simulated read/write failures during auto-insertion. | Each failure is returned and no success is reported. |
| `F-SDATA-T-004` | `F-SDATA-FR-005` | Update an indexed record successfully. | The specified record is replaced and collection length/order are preserved. |
| `F-SDATA-T-005` | `F-SDATA-FR-006` | Exercise read, closure, and write failures during an indexed update. | A read failure skips the closure; a closure failure skips the write; write errors remain observable. |
| `F-SDATA-T-006` | `F-SDATA-FR-007`, `F-SDATA-FR-008`, `F-SDATA-FR-009` | Upsert a key that is before, equal to, between, and after existing records. | The returned index is correct; matches are replaced and misses inserted in key order. |
| `F-SDATA-T-007` | `F-SDATA-FR-008` | Exercise undefined comparison and simulated read/write errors during upsert. | Errors remain observable and do not produce a successful result. |
| `F-SDATA-T-008` | `F-SDATA-FR-010`, `F-SDATA-FR-011`, `F-SDATA-LP-005` | Verify optional mutable access on a vector and reject an out-of-range index. | A valid borrow mutates the selected value; invalid access returns an error. |
| `F-SDATA-T-009` | `F-SDATA-LP-002`, `F-SDATA-LP-003`, `F-SDATA-LP-004` | Verify update and insertion operations work without imposing `Clone` on the record type. | A non-`Clone` record type compiles and supports operations not requiring cloning. |
| `F-SDATA-T-010` | `F-SDATA-FR-013`, `F-SDATA-LP-007` | Update a matching key or create an absent key by passing `None` and inserting the returned value at the discovered key position. | Existing records are updated; absent records are inserted in key order. |
| `F-SDATA-T-011` | `F-SDATA-FR-013` | Exercise search, closure, and write failures during key-based update, including auto-insert write failure. | Failures remain observable; the closure is skipped after search/read failure and no write occurs after closure failure. |
| `F-SDATA-T-012` | `F-SDATA-FR-013`, `F-SDATA-LP-007` | Verify an absent key is inserted at the position found by the initial lookup without a second search or redundant candidate read. | The value is inserted in sorted order using only the two reads required by the binary search. |
| `F-SDATA-T-013` | `F-SDATA-LP-001`, `F-SDATA-LP-002` | Exercise reader iteration and writer operations, including invalid indexes, using the non-`Clone` contract backend. | All implemented read/write methods preserve values and report invalid indexes. |
| `F-SDATA-T-014` | `F-SDATA-LP-001`, `F-SDATA-LP-002` | Exercise simulated backend iteration, all writer operations, and success/failure boundaries. | The test backend contract paths return expected values and failures. |

#### Test location

| Test ID | File | Test name |
|---|---|---|
| `F-SDATA-T-001` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `container_composes_reader_and_writer` |
| `F-SDATA-T-002` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `auto_insert_orders_and_replaces_records` |
| `F-SDATA-T-003` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `auto_insert_propagates_read_and_write_errors` |
| `F-SDATA-T-004` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `update_reads_transforms_and_writes_record` |
| `F-SDATA-T-005` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `update_stops_after_read_or_closure_failure_and_propagates_write_errors` |
| `F-SDATA-T-006` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `upsert_inserts_or_replaces_by_key` |
| `F-SDATA-T-007` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `upsert_propagates_read_comparison_and_write_errors` |
| `F-SDATA-T-008` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `mutable_extension_returns_checked_vector_access` |
| `F-SDATA-T-009` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `container_operations_support_non_clone_records` |
| `F-SDATA-T-010` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `update_by_key_updates_or_auto_inserts` |
| `F-SDATA-T-011` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `update_by_key_propagates_read_closure_and_write_errors` |
| `F-SDATA-T-012` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `update_by_key_reuses_the_missing_key_insertion_position` |
| `F-SDATA-T-013` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `non_clone_backend_reader_and_writer_contract_handles_boundaries` |
| `F-SDATA-T-014` | `rust_serial_file/src/adapter/abstract_data_container.rs` | `simulated_backend_reader_and_writer_contract_handles_boundaries` |

#### Test results

| Test ID | Date of run | Git hash | Status |
|---|---|---|---|
| `F-SDATA-T-001` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-002` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-003` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-004` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-005` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-006` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-007` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-008` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-009` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-010` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-011` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-012` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-013` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SDATA-T-014` | 2026-12-23 | `fa301de` | ✅ Success |

#### Notes

- Latest run (2026-12-23, `fa301de`): `cargo llvm-cov --all-targets` and `cargo
  test --doc` in `rust_serial_file/`. All 242 tests of the crate passed.

#### Warning notes

- None.

### Acceptance criteria

1. `SerialDataContainer<T>` publicly extends both reader and writer traits.
2. `serial_auto_insert`, `serial_update`, `serial_update_by_key`, and
    `serial_upsert` have unambiguous ordering, replacement, return, and failure
    semantics.
3. Optional `serial_get_mut` does not constrain the backend-neutral core
   trait or require persistent backends to return borrowed records.
4. Tests cover success, boundaries, comparison failures, and simulated
   backend failures.
5. Existing reader and writer behavior remains unchanged.
6. Applicable tests, formatting, Clippy, and build checks pass.

## Code coverage

### Current coverage results

- **Tool and command:** `cargo llvm-cov --all-targets --summary-only`
  (`cargo-llvm-cov` 0.9.2) in `rust_serial_file/`. Branch coverage is `N/A`
  because it needs a nightly compiler.
- **Date of run:** 2026-12-23
- **Git hash:** `fa301de`

| File name | Function coverage | Line coverage | Region coverage | Branch coverage |
|---|---|---|---|---|
| `rust_serial_file/src/adapter/abstract_data_container.rs` | 96.67% (58/60) | 98.09% (513/523) | 97.01% (745/768) | N/A |

### Coverage notes

- **`rust_serial_file/src/adapter/abstract_data_container.rs`:** lines
  677-679 and 726-728 are never executed. They are the two uncovered
  functions: update closures in a test which checks that the closure is not
  called after a read failure, so not executing them is the expected result.
  The other missed lines and regions are counts per generic instantiation.
  No further plan.

## Out of scope

- Persistent backend implementations: the file backend is specified in
  [struct_file.md](struct_file.md), and no other exists.
- A serialization format or schema.
- Atomic transactions or rollback guarantees beyond those documented by
  individual backends.
- Requiring borrowed mutable access from all `SerialDataContainer<T>`
  implementations.
- Concurrent mutation and synchronization policy.
