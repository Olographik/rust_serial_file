---
type: feature
short_name: SSCRATE
status: done
road_maps: []
verified_commit: 432d32f
---

# Serialized Struct Crate

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.5
- **Short description:** Extract the `serialized_struct` module of
  `rust_serial_file` into its own dependency-light crate that builds for
  `wasm32-unknown-unknown`, so browser code and the host server can share
  record definitions without pulling `utils` or `rand`.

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

`EncodeRaw`, `DecodeRaw` and `SerializedStruct` (today in
`rust_serial_file/src/serialized_struct/mod.rs`) are the wire format used
between a WebAssembly browser client and a host server. To use them, the
browser build currently has to depend on the whole `rust_serial_file` crate,
which depends on `utils`, which depends on `rand` (and through it
`getrandom`). `getrandom` does not compile for `wasm32-unknown-unknown`
without extra configuration, and the file, lock and atlas modules are useless
in a browser anyway.

This document specifies a new workspace crate, `serialized_struct/`, that
owns these traits and their primitive implementations and depends on nothing
that is incompatible with WebAssembly. `rust_serial_file` depends on the new
crate and re-exports it at its existing path, so downstream code keeps
compiling. The derive macro in `serialized_struct_derive` keeps working with
both import styles.

Intended users: the WebAssembly client, the host server, and every existing
user of `rust_serial_file::serialized_struct`.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|
| 0.2 | 2026-11-25 | Olographik | Modified `F-SSCRATE-DS-002` (derived `usize`/`isize` fields are 64-bit, see [pointer_sized_fields.md](../../../../serialized_struct_derive/docs/features/single/pointer_sized_fields.md)). Added `F-SSCRATE-FR-008` (`BlobRef` handle type for dynamic storage) and tests `F-SSCRATE-T-008`, `F-SSCRATE-T-009`. Out of scope updated. |
| 0.3 | 2026-11-25 | Olographik | Implementation done (`F-SSCRATE-P-001` to `F-SSCRATE-P-005`): checklist, test results, coverage and implementation reflection filled in. Crate name `serialized_struct` confirmed. `F-SSCRATE-P-003` completion criteria no longer include `F-SSCRATE-T-009`, which needs the derive change of [pointer_sized_fields.md](../../../../serialized_struct_derive/docs/features/single/pointer_sized_fields.md). No requirement changed. |
| 0.4 | 2026-11-25 | Olographik | `usize`/`isize` are no longer encodable: modified `F-SSCRATE-FR-002` (removed from the primitive implementations) and `F-SSCRATE-DS-002` (rejected instead of target-width; see [pointer_sized_fields.md](../../../../serialized_struct_derive/docs/features/single/pointer_sized_fields.md) revision 0.3). `F-SSCRATE-T-009` redefined as compile-fail checks and run. All tests re-run on `6fc4c4d`; `F-SSCRATE-T-007` now passes, since `rust_python_file` tests link (pyo3 `extension-module` made opt-in, see [example.md](../../../../rust_python_file/docs/features/single/example.md)). Notes, warning notes, coverage and reflection updated. |
| 0.5 | 2026-12-23 | `Olographik` | No behavior changed. Moved from `serialized_struct/doc/requirements/serialized_struct_crate.md` and converted to the feature document format: YAML header, unique IDs (`SSC-SST-FR-…` became `F-SSCRATE-FR-…`, likewise `DS`; `SSC-SST-RS-…` became `F-SSCRATE-LP-…`; `P-…` and `T-…` became `F-SSCRATE-P-…` and `F-SSCRATE-T-…`). Statements about the workspace that were no longer true were corrected. All tests and the coverage were run again. |

## Goals and scope

### Goals

- A browser project can depend on `serialized_struct` (and optionally
  `serialized_struct_derive`) alone and build for `wasm32-unknown-unknown`.
- The byte format of every existing type and derived struct is unchanged, so
  files written before the split are read identically after it.
- Existing code using `rust_serial_file::serialized_struct::*` keeps
  compiling without edits.

### Scope

- New crate `serialized_struct/` holding the content of
  `rust_serial_file/src/serialized_struct/mod.rs` (traits, macros, primitive
  implementations) and its tests.
- `rust_serial_file`: replace the module by a re-export of the new crate.
- `serialized_struct_derive`: no change to generated code is required (see
  `F-SSCRATE-LP-003`); an optional `derive` feature on the new crate re-exports
  the macro.
- The document of the traits, [encode_decode_raw.md](encode_decode_raw.md),
  belongs to the new crate.
- Unchanged: trait names, method signatures, the little-endian encoding, and
  the `SIZE` constants.

## Assumptions and dependencies

- The browser build uses `wasm32-unknown-unknown` (via `wasm-bindgen` or
  `wasm-pack`); no WASI or Emscripten specific API is needed.
- Dependencies of the new crate: `anyhow` only (it builds for
  `wasm32-unknown-unknown`). Optional: `serialized_struct_derive` behind the
  `derive` feature.
- No dependency, direct or transitive, on `rand`, `getrandom`, `utils`, or any
  crate needing OS facilities.
- Rust edition 2024, like `rust_serial_file` and `utils`. No MSRV is declared
  beyond what edition 2024 requires.
- The `wasm32-unknown-unknown` target must be installed
  (`rustup target add wasm32-unknown-unknown`) to run the WebAssembly checks.

## Requirements

### Functional requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-SSCRATE-FR-001` | A new workspace crate named `serialized_struct` shall provide `EncodeRaw`, `DecodeRaw` and `SerializedStruct` at its crate root, with the same definitions and default methods as the current module. | 0.1 |
| `F-SSCRATE-FR-002` | The crate shall implement the three traits for `u8`, `u16`, `u32`, `u64`, `u128`, `i8`, `i16`, `i32`, `i64`, `i128`, `f32` and `f64`. It shall not implement them for `usize` or `isize`. | 0.4 |
| `F-SSCRATE-FR-003` | The crate shall build with `cargo build --target wasm32-unknown-unknown`, with default features and with the `derive` feature. | 0.1 |
| `F-SSCRATE-FR-004` | `rust_serial_file` shall depend on the new crate and expose it as `rust_serial_file::serialized_struct` (`pub use serialized_struct;`), so the trait paths used today stay valid. | 0.1 |
| `F-SSCRATE-FR-005` | `rust_serial_file/src/serialized_struct/` shall be removed; there shall be a single definition of each trait in the workspace, so a type implementing the traits through one path is accepted by APIs using the other path. | 0.1 |
| `F-SSCRATE-FR-006` | An optional cargo feature `derive` shall re-export the `SerializedStruct` derive macro from `serialized_struct_derive`, so a browser project can write `use serialized_struct::SerializedStruct;` and get both the trait and the derive. | 0.1 |
| `F-SSCRATE-FR-007` | A struct deriving `SerializedStruct` shall compile when the user imports the traits through either `serialized_struct` (new crate) or `rust_serial_file::serialized_struct` (re-export). | 0.1 |
| `F-SSCRATE-FR-008` | The crate shall provide `BlobRef { offset: u64, len: u32 }`, a 12-byte `SerializedStruct` (offset then length, little-endian) used as a record field pointing into a blob file ([dynamic_storage.md](../../../../rust_serial_file/docs/features/single/dynamic_storage.md)). `BlobRef::EMPTY` (`offset = 0`, `len = 0`) means an empty value with no storage. It holds no I/O, so records using it still build for WebAssembly. | 0.2 |

### Data and serialization

| ID | Requirement | Revision |
|---|---|---|
| `F-SSCRATE-DS-001` | Encoded bytes for every primitive and every derived struct shall be identical before and after the split (little-endian, fields in declaration order, no padding). | 0.1 |
| `F-SSCRATE-DS-002` | `usize` and `isize` are 4 bytes on `wasm32` and 8 bytes on 64-bit hosts, so they shall not be encodable: they do not implement the traits (`F-SSCRATE-FR-002`) and the derives reject fields of these types at compile time (`F-PTRFLD-FR-001` to `F-PTRFLD-FR-004`). The crate documentation shall explain this and point to fixed-width types or hand-written implementations. | 0.4 |
| `F-SSCRATE-DS-003` | Checked methods `try_encode`/`try_decode` shall keep reporting buffers shorter than `SIZE` as errors, as specified in [encode_decode_raw.md](encode_decode_raw.md). | 0.1 |

### Language and platform requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-SSCRATE-LP-001` | The crate shall not use `unsafe` code. | 0.1 |
| `F-SSCRATE-LP-002` | The crate's dependency tree (`cargo tree -p serialized_struct --target wasm32-unknown-unknown -e normal`) shall contain neither `rand` nor `getrandom` nor `utils`. | 0.1 |
| `F-SSCRATE-LP-003` | The derive macro keeps emitting the relative path `serialized_struct::…`. This path resolves to the new crate when it is a dependency, and to the re-exported module when the user has `use rust_serial_file::serialized_struct;`. The macro shall not switch to `::serialized_struct::…`, which would break users that only depend on `rust_serial_file`. | 0.1 |
| `F-SSCRATE-LP-004` | Edition 2024, same as `rust_serial_file`. | 0.1 |

## Public API

```rust
// serialized_struct/src/lib.rs
pub trait EncodeRaw { fn encode(&self, data: &mut [u8]) -> usize; }

pub trait DecodeRaw {
    fn from_le_bytes_slices(data: &[u8], offset: &mut usize) -> Self;
    fn from_le_bytes_only(data: &[u8]) -> Self where Self: Sized;
}

pub trait SerializedStruct: DecodeRaw + EncodeRaw {
    const SIZE: usize;
    fn try_encode(&self, data: &mut [u8]) -> anyhow::Result<usize> where Self: Sized;
    fn try_decode(data: &[u8]) -> anyhow::Result<Self> where Self: Sized;
}

#[cfg(feature = "derive")]
pub use serialized_struct_derive::SerializedStruct;

// rust_serial_file/src/lib.rs
pub use serialized_struct;
```

Browser usage:

```toml
[dependencies]
serialized_struct = { path = "../serialized_struct", features = ["derive"] }
```

```rust
use serialized_struct::{SerializedStruct, DecodeRaw, EncodeRaw};

#[derive(SerializedStruct)]
pub struct Sample { pub time: u64, pub value: f64 }
```

## Errors and failure behavior

- Unchanged from [encode_decode_raw.md](encode_decode_raw.md): the raw methods
  panic on short slices (documented behavior), the checked methods return
  `anyhow::Error`.
- No new failure mode is introduced by the split.

## Safety and security

- None: no `unsafe` code is allowed (`F-SSCRATE-LP-001`).
- Bytes received from the browser are untrusted. Decoding a primitive accepts
  any bit pattern, so decoding cannot cause undefined behavior; callers must
  use `try_decode` (or check length) on untrusted buffers to avoid panics.

## Compatibility

- Source compatibility: `rust_serial_file::serialized_struct::{EncodeRaw,
  DecodeRaw, SerializedStruct}` and the module path used with
  `use rust_serial_file::serialized_struct;` keep working (`F-SSCRATE-FR-004`).
- `rust_python_file` keeps compiling without change.
- Data compatibility: byte format unchanged (`F-SSCRATE-DS-001`).
- Migration for downstream projects (optional): replace
  `rust_serial_file::serialized_struct` by `serialized_struct` to drop the
  dependency on `rust_serial_file` in browser code.

## Performance and resource use

- No change: the code is moved, not rewritten. Non-goal: any performance
  improvement.

## Phases

### Phase planning and reflection

| Phase ID | Phase and implementation steps | Dependencies | Completion criteria |
|---|---|---|---|
| `F-SSCRATE-P-001` | **Create the crate:** add `serialized_struct/` (`Cargo.toml`, `src/lib.rs`) with the content of the current module, move `tests/serialized_struct_raw.rs` into it, add the `derive` feature. | None | `cargo test -p serialized_struct` passes; the crate has no dependency other than `anyhow` (and optional derive). |
| `F-SSCRATE-P-002` | **Switch `rust_serial_file`:** add the dependency, replace `mod serialized_struct` by `pub use serialized_struct;`, delete the old module, fix internal `crate::serialized_struct` paths. | `F-SSCRATE-P-001` | `rust_serial_file` and `rust_python_file` build and all their tests pass unchanged. |
| `F-SSCRATE-P-003` | **WebAssembly check and `BlobRef`:** add `BlobRef`; build the crate (with and without `derive`) for `wasm32-unknown-unknown`, check `cargo tree` for forbidden crates, add a test deriving a struct through each import path. | `F-SSCRATE-P-002` | `F-SSCRATE-FR-003`, `F-SSCRATE-FR-007`, `F-SSCRATE-FR-008` and `F-SSCRATE-LP-002` verified (`F-SSCRATE-T-006`, `F-SSCRATE-T-008`). `F-SSCRATE-T-009` is run with the derive change ([pointer_sized_fields.md](../../../../serialized_struct_derive/docs/features/single/pointer_sized_fields.md) `F-PTRFLD-P-002`). |
| `F-SSCRATE-P-004` | **Coverage:** run the tests with coverage for the touched files only and record the results in [Code coverage](#code-coverage). | `F-SSCRATE-P-001` to `F-SSCRATE-P-003` | Coverage is measured for every touched file, the results are recorded, and any uncovered code is justified. |
| `F-SSCRATE-P-005` | **Documentation:** update this document, move [encode_decode_raw.md](encode_decode_raw.md) into the new crate, add crate-level docs (WebAssembly usage and the `usize` warning). | `F-SSCRATE-P-004` | The document matches the implemented behavior and test results; public items have up-to-date doc comments. |

### Current implementation checklist

- [x] `F-SSCRATE-P-001` — Create the serialized_struct crate — Done
- [x] `F-SSCRATE-P-002` — Re-export from rust_serial_file — Done
- [x] `F-SSCRATE-P-003` — WebAssembly build check and BlobRef — Done
- [x] `F-SSCRATE-P-004` — Coverage of touched files — Done
- [x] `F-SSCRATE-P-005` — Documentation update — Done

**Planning reflection (complete before implementation):**

- The work is a move plus a re-export; splitting it into "create", "switch"
  and "verify on WASM" lets each step be built and tested on its own and
  keeps `rust_serial_file` green between steps.
- `F-SSCRATE-P-002` depends on `F-SSCRATE-P-001` only. `F-SSCRATE-P-003` needs
  both because the import-path test uses the re-export.
- Risk: the derive macro's relative path (`F-SSCRATE-LP-003`). If a user has
  both the crate and the re-export in scope under the same name with different
  items, resolution breaks; `F-SSCRATE-FR-005` (single definition) removes that
  risk. Risk: installing the WASM target may need network access in CI.
- Confirmed: the crate name `serialized_struct` (chosen because it is
  exactly the path the derive macro already emits).

**Implementation reflection (update as work progresses):**

- The plan held. The code moved with `git mv` and only gained doc comments;
  no internal path changed in `rust_serial_file`, because
  `crate::serialized_struct` resolves through the `pub use` re-export.
- [encode_decode_raw.md](encode_decode_raw.md) moved to the new crate.
- `BlobRef` implements the traits by hand: the derive emits
  `serialized_struct::…`, which does not resolve inside the crate itself.
- `F-SSCRATE-P-003` criteria changed: `F-SSCRATE-T-009` checked the 64-bit
  layout of derived `usize`/`isize` fields, which only existed after the derive
  change. In revision 0.4 these types are rejected instead; `F-SSCRATE-T-009`
  became a compile-fail check and passes.
- Revision 0.4: `usize`/`isize` implementations removed. Nothing in the
  workspace used them as records.
- When the crate was extracted, `rust_serial_file` still pulled `rand` through
  `utils`. That dependency was removed by
  [random_injection.md](../../../../utils/docs/features/single/random_injection.md).
  The browser client does not need `rust_serial_file` in either case.

## Testing and acceptance criteria

### Tests

No black-box test has been written for this feature: it was completed before
black-box tests became part of the project workflow, and it is verified by the
tests below. One is required before the behavior of this feature changes
again.

| Test ID | Requirement IDs | Description | Success requirements |
|---|---|---|---|
| `F-SSCRATE-T-001` | `F-SSCRATE-FR-001`, `F-SSCRATE-FR-002`, `F-SSCRATE-DS-001`, `F-SSCRATE-DS-003` | Existing primitive round-trip and checked encode/decode tests, moved to the new crate. | All pass unchanged; encoded bytes equal the `to_le_bytes` of each value. |
| `F-SSCRATE-T-002` | `F-SSCRATE-FR-006`, `F-SSCRATE-FR-007`, `F-SSCRATE-LP-003` | Derive a struct using `serialized_struct::SerializedStruct` from the new crate with the `derive` feature. | Compiles; `SIZE` equals the sum of field sizes; round trip returns the same value. |
| `F-SSCRATE-T-003` | `F-SSCRATE-FR-004`, `F-SSCRATE-FR-007` | In `rust_serial_file`, derive a struct with `use rust_serial_file::serialized_struct;` and store it in a `StructFile`. | Compiles and round-trips through the file. |
| `F-SSCRATE-T-004` | `F-SSCRATE-FR-005` | A type implementing the traits from the new crate is accepted by `StructFile<T>`. | Compiles (single trait definition). |
| `F-SSCRATE-T-005` | `F-SSCRATE-DS-001` | Golden bytes: encode a fixed derived struct and compare with a byte array captured before the split. | Bytes are equal. |
| `F-SSCRATE-T-006` | `F-SSCRATE-FR-003`, `F-SSCRATE-LP-002` | `cargo build -p serialized_struct --target wasm32-unknown-unknown` (default and `--features derive`) and `cargo tree` check. | Both builds succeed; `rand`, `getrandom`, `utils` absent from the tree. |
| `F-SSCRATE-T-007` | `F-SSCRATE-FR-004` | Build and test `rust_serial_file` and `rust_python_file` (`cargo test`). | All existing tests pass without source changes in tests other than moved files. |
| `F-SSCRATE-T-008` | `F-SSCRATE-FR-008` | `BlobRef` round trip and golden bytes; `BlobRef::EMPTY.is_empty()`. | `SIZE == 12`; bytes are offset then len, little-endian. |
| `F-SSCRATE-T-009` | `F-SSCRATE-FR-002`, `F-SSCRATE-DS-002` | `compile_fail` doc tests: `usize` and `isize` used as `SerializedStruct`; `trybuild` tests of derived structs with such fields ([pointer_sized_fields.md](../../../../serialized_struct_derive/docs/features/single/pointer_sized_fields.md) `F-PTRFLD-T-002` to `F-PTRFLD-T-004`). | None of them compiles. |

#### Test location

| Test ID | File | Test name |
|---|---|---|
| `F-SSCRATE-T-001` | `serialized_struct/tests/serialized_struct_raw.rs` | existing test functions (moved) |
| `F-SSCRATE-T-002` | `serialized_struct/tests/derive.rs` | `derives_through_new_crate` |
| `F-SSCRATE-T-003` | `rust_serial_file/tests/struct_file.rs` | `derives_through_reexport` |
| `F-SSCRATE-T-004` | `rust_serial_file/tests/struct_file.rs` | `accepts_type_from_new_crate` |
| `F-SSCRATE-T-005` | `serialized_struct/tests/derive.rs` | `derived_layout_matches_golden_bytes` |
| `F-SSCRATE-T-006` | Shell check (documented command) | `wasm32 build + cargo tree` |
| `F-SSCRATE-T-007` | Workspace (`cargo test` in each crate) | all |
| `F-SSCRATE-T-008` | `serialized_struct/tests/blob_ref.rs` | `blob_ref_layout` |
| `F-SSCRATE-T-009` | `serialized_struct/src/lib.rs` (crate doc tests), `serialized_struct/tests/compile_fail.rs` | `compile_fail` blocks, `pointer_sized_fields_are_rejected` |

#### Test results

| Test ID | Date of run | Git hash | Status |
|---|---|---|---|
| `F-SSCRATE-T-001` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SSCRATE-T-002` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SSCRATE-T-003` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SSCRATE-T-004` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SSCRATE-T-005` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SSCRATE-T-006` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SSCRATE-T-007` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SSCRATE-T-008` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-SSCRATE-T-009` | 2026-12-23 | `fa301de` | ✅ Success |

#### Notes

- Latest run (2026-12-23, `fa301de`): `cargo llvm-cov --all-targets
  --all-features` and `cargo test --doc --all-features` in
  `serialized_struct/`. All 16 tests of the crate passed. The
  `wasm32-unknown-unknown` builds and the `cargo tree` check of
  `F-SSCRATE-T-006` were repeated.
- Commands (re-run on `6fc4c4d`): `cargo test --all-features` in
  `serialized_struct/` (16 tests: `F-SSCRATE-T-001`, `F-SSCRATE-T-002`,
  `F-SSCRATE-T-005`, `F-SSCRATE-T-008`, `F-SSCRATE-T-009`, the `derive` feature
  test and the `trybuild` compile-fail run), `cargo test` in
  `rust_serial_file/` (`F-SSCRATE-T-003`, `F-SSCRATE-T-004`, `F-SSCRATE-T-007`:
  202 tests, including doc tests) and in `rust_python_file/`
  (`F-SSCRATE-T-007`: 7 tests). `cargo fmt --check` and `cargo clippy
  --all-targets --all-features` clean in `serialized_struct` and
  `rust_serial_file`.
- `F-SSCRATE-T-001`: the `usize`/`isize` round trips and size checks were
  removed from `serialized_struct_raw.rs` with the implementations (revision
  0.4).
- `F-SSCRATE-T-005`: the golden bytes are written out by hand from the
  little-endian rules; the encoder code is the pre-split code moved unchanged,
  so the bytes are those produced before the split.
- `F-SSCRATE-T-006`: `cargo build --target wasm32-unknown-unknown` with and
  without `--features derive`, plus `cargo build --tests --features derive
  --target wasm32-unknown-unknown` (derived structs and `BlobRef` compile for
  wasm32). `cargo tree --target wasm32-unknown-unknown -e normal --features
  derive` lists only `anyhow` and `serialized_struct_derive` (and its
  proc-macro dependencies).
- `F-SSCRATE-T-007`: on `daba46e`, `rust_python_file` test binaries did not
  link (pyo3 `extension-module` linked no libpython). Fixed on `b9e5eb5` by
  making that feature opt-in; `rust_python_file` `cargo test` must not use
  `--all-features`, which turns it back on.

#### Warning notes

- None.

### Acceptance criteria

1. The browser project builds for `wasm32-unknown-unknown` depending only on
   `serialized_struct` (and optionally the derive).
2. Byte format is unchanged (golden test).
3. Existing users of `rust_serial_file::serialized_struct` compile unchanged.
4. `cargo fmt`, `cargo clippy`, build and tests pass for every touched crate.

## Code coverage

### Current coverage results

- **Tool and command:** `cargo llvm-cov --all-targets --all-features
  --summary-only` (`cargo-llvm-cov` 0.9.2) in `serialized_struct/`. Branch
  coverage is `N/A` because it needs a nightly compiler.
- **Date of run:** 2026-12-23
- **Git hash:** `fa301de`

| File name | Function coverage | Line coverage | Region coverage | Branch coverage |
|---|---|---|---|---|
| `serialized_struct/src/lib.rs` | 100.00% (9/9) | 100.00% (52/52) | 100.00% (69/69) | N/A |

### Coverage notes

- None. Branch coverage is `N/A`: it needs a nightly toolchain
  (`--branch`), and the file has no reported branches.

## Out of scope

- `no_std` support (would allow embedded targets); possible later with
  `anyhow` default features off. Decision: Olographik.
- Variable-length (dynamic) data inside `SerializedStruct` itself; only the
  `BlobRef` handle lives here, the storage is in `rust_serial_file`.
- A portable built-in encoding for `usize`/`isize`: rejected in revision 0.4
  (they do not compile instead).
- A Cargo workspace root (`Cargo.toml` with `[workspace]`) for the repository;
  the crates stay independent as today.
