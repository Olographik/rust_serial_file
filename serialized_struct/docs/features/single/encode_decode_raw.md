---
type: feature
short_name: RAWENC
status: done
road_maps: []
verified_commit: 432d32f
---

# Raw Encode and Decode

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.4
- **Short description:** Expose raw little-endian `EncodeRaw` and `DecodeRaw`
  traits and provide opt-in checked encode/decode methods for fixed-layout
  serialized values.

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

Specify the public raw serialization traits declared by
`serialized_struct/src/lib.rs` (the `serialized_struct` crate, extracted from
`rust_serial_file/src/serialized_struct/mod.rs`; see
[serialized_struct_crate.md](serialized_struct_crate.md)). `EncodeRaw` writes a
value's little-endian representation into a caller-provided byte slice.
`DecodeRaw` reconstructs a value from a byte slice and supports advancing a
caller-owned offset when decoding sequential fields.

The public crate module shall expose these traits as
`rust_serial_file::serialized_struct::EncodeRaw` and
`rust_serial_file::serialized_struct::DecodeRaw`. Since revision 0.2 these
paths go through a re-export of the `serialized_struct` crate, where the same
traits are also available as `serialized_struct::EncodeRaw` and
`serialized_struct::DecodeRaw`. Coverage figures below predate the move and
refer to the old file. The module also contains
`SerializedStruct`, which composes both traits and provides a fixed-size
constant used by other serialization components.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|
| 0.2 | 2026-11-25 | Olographik | Moved to the `serialized_struct` crate (see [serialized_struct_crate.md](serialized_struct_crate.md)); test paths updated. No requirement changed. |
| 0.3 | 2026-11-25 | Olographik | Modified `F-RAWENC-FR-006` (`usize`/`isize` removed from the primitive implementations) and `F-RAWENC-DS-004` (they shall not implement the traits). Compatibility and Out of scope updated. Tests `F-RAWENC-T-002` and `F-RAWENC-T-004` no longer cover `usize`/`isize`. |
| 0.4 | 2026-12-23 | `Olographik` | No behavior changed. Moved from `serialized_struct/doc/requirements/encode_decode_raw.md` and converted to the feature document format: YAML header, unique IDs (`RSF-FR-…` became `F-RAWENC-FR-…`, likewise `DS`; `RSF-RS-…` became `F-RAWENC-LP-…`; `P-…` and `T-…` became `F-RAWENC-P-…` and `F-RAWENC-T-…`), Revision column, separate test tables, and closing phases. Statements about the workspace that were no longer true were corrected. All tests and the coverage were run again. |

## Goals and scope

### Goals

- Provide a stable, documented public path to `EncodeRaw` and `DecodeRaw`.
- Define little-endian encoding and decoding semantics for the primitive
  implementations.
- Preserve offset-based decoding so structured values can decode consecutive
  fields from one byte slice.
- Verify public access and representative round trips without changing the
  serialized format or derive-macro behavior.

### Scope

- Specify public exposure and behavior of `EncodeRaw`, `DecodeRaw`, and their
  existing primitive implementations in `src/serialized_struct/mod.rs`.
- Specify the existing `from_le_bytes_only` convenience method and the role
  of `SerializedStruct` as a supporting trait.
- Add opt-in `try_encode` and `try_decode` methods for checked use without
  changing the existing infallible raw methods.
- Verify the public module path made available by the crate root.
- Preserve the signatures and byte representation used by existing consumers.

## Assumptions and dependencies

- The crate root publicly declares the `serialized_struct` module.
- `EncodeRaw` and `DecodeRaw` remain traits in the `serialized_struct` module;
  no additional external dependency is required to use them.
- Raw numeric values use the standard Rust `to_le_bytes` and `from_le_bytes`
  conversions.
- Callers of the raw methods provide slices large enough for the values being
  encoded or decoded; those methods remain infallible and do not return a
  structured short-buffer error. Callers with uncertain buffer lengths may use
  `try_encode` and `try_decode`.
- The derive macros in `serialized_struct_derive` consume these traits, but
  changes to macro behavior are not part of this requirement.
- The crate uses Rust edition 2024. The project-wide MSRV applies.

## Requirements

### Functional requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-RAWENC-FR-001` | The crate shall expose the `serialized_struct` module publicly so downstream code can address the raw serialization traits through the crate's public API. | 0.1 |
| `F-RAWENC-FR-002` | The module shall expose public `EncodeRaw` and `DecodeRaw` traits under `serialized_struct::EncodeRaw` and `serialized_struct::DecodeRaw`. | 0.1 |
| `F-RAWENC-FR-003` | `EncodeRaw::encode` shall write the receiver's little-endian bytes at the beginning of the supplied buffer and return the number of bytes written. | 0.1 |
| `F-RAWENC-FR-004` | `DecodeRaw::from_le_bytes_slices` shall decode one value beginning at the caller-provided offset and advance the offset by the decoded value's byte width. | 0.1 |
| `F-RAWENC-FR-005` | `DecodeRaw::from_le_bytes_only` shall decode from offset zero and ignore trailing bytes beyond the decoded value. | 0.1 |
| `F-RAWENC-FR-006` | Primitive implementations shall cover the fixed-width signed and unsigned integers and `f32`/`f64`: `u8`, `u16`, `u32`, `u64`, `u128`, `i8`, `i16`, `i32`, `i64`, `i128`, `f32`, and `f64`. *(Revision 0.3: `usize` and `isize` removed.)* | 0.3 |
| `F-RAWENC-FR-007` | The `SerializedStruct` trait shall remain public, extend both raw traits, and expose `SIZE` for existing fixed-layout serialization consumers. | 0.1 |
| `F-RAWENC-FR-008` | `SerializedStruct::try_encode` shall verify the destination has at least `SIZE` bytes before calling `encode`, returning `Ok(bytes_written)` on success and `Err` for an undersized destination. | 0.1 |
| `F-RAWENC-FR-009` | `SerializedStruct::try_decode` shall verify the source has at least `SIZE` bytes before decoding, returning the decoded value on success and `Err` for insufficient input. Trailing bytes shall be ignored, matching `from_le_bytes_only`. | 0.1 |
| `F-RAWENC-FR-010` | The checked methods shall be opt-in and shall not change the signatures, behavior, or execution path of `encode`, `from_le_bytes_slices`, or `from_le_bytes_only`. | 0.1 |

### Data and serialization

| ID | Requirement | Revision |
|---|---|---|
| `F-RAWENC-DS-001` | Integer and floating-point representations shall use their standard Rust little-endian byte encodings with no added header or framing bytes. | 0.1 |
| `F-RAWENC-DS-002` | Sequential decoding shall consume bytes in field order by updating the shared offset after each successful field decode. | 0.1 |
| `F-RAWENC-DS-003` | Encoded width shall match the primitive type's `size_of::<T>()`; `SerializedStruct::SIZE` for primitive implementations shall match that width. | 0.1 |
| `F-RAWENC-DS-004` | `usize` and `isize` shall not implement `EncodeRaw`, `DecodeRaw` or `SerializedStruct`, because their width depends on the target and the encoded layout must be platform independent. *(Revision 0.3: replaces "`usize` and `isize` use the target architecture's width".)* | 0.3 |

### Language and platform requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-RAWENC-LP-001` | `EncodeRaw` shall encode through `&self` into a caller-owned mutable byte slice and return `usize`. | 0.1 |
| `F-RAWENC-LP-002` | `DecodeRaw` shall construct an owned `Self` from a borrowed byte slice; offset-based decoding shall mutate only the supplied `usize` offset. | 0.1 |
| `F-RAWENC-LP-003` | The traits shall not impose additional `Copy`, `Clone`, or serialization-library bounds beyond the requirements of each implementation. | 0.1 |
| `F-RAWENC-LP-004` | Existing public trait and method names and signatures shall remain source-compatible. | 0.1 |
| `F-RAWENC-LP-005` | Checked methods shall return `anyhow::Result`; they shall require only the existing `SerializedStruct` size metadata and shall not add `Clone` or `Copy` bounds. | 0.1 |

## Public API

The required trait surface is:

```rust
pub trait EncodeRaw {
    fn encode(&self, data: &mut [u8]) -> usize;
}

pub trait DecodeRaw {
    fn from_le_bytes_slices(data: &[u8], offset: &mut usize) -> Self;

    fn from_le_bytes_only(data: &[u8]) -> Self
    where
        Self: Sized;
}

pub trait SerializedStruct: DecodeRaw + EncodeRaw {
    const SIZE: usize;

    fn try_encode(&self, data: &mut [u8]) -> anyhow::Result<usize>
    where
        Self: Sized;

    fn try_decode(data: &[u8]) -> anyhow::Result<Self>
    where
        Self: Sized;
}
```

The public path shall be:

```rust
use rust_serial_file::serialized_struct::{DecodeRaw, EncodeRaw};
```

Checked calls are available for types implementing `SerializedStruct`:

```rust
use rust_serial_file::serialized_struct::SerializedStruct;

let written = value.try_encode(&mut output)?;
let decoded = MyRecord::try_decode(&input)?;
```

- `encode` returns the number of bytes emitted; callers are responsible for
  providing a sufficiently large output slice.
- `from_le_bytes_slices` reads one value at the current offset and advances
  that offset by the value width.
- `from_le_bytes_only` is a convenience operation starting at byte zero.
- `try_encode` and `try_decode` validate the buffer length against `SIZE`
  before delegating to the existing raw operation. They accept buffers longer
  than `SIZE`; trailing input is ignored by `try_decode`.
- Primitive implementations retain the type's standard little-endian
  representation.

## Errors and failure behavior

- The current trait methods do not return `Result`; this requirement preserves
  their infallible signatures.
- A buffer that is too short for an encode or decode operation violates the
  caller precondition. The existing implementations may panic through slice
  indexing or byte-array conversion; callers shall validate buffer lengths
  before calling.
- The offset used with `from_le_bytes_slices` must identify a valid range
  containing the complete encoded value. The current API does not provide
  checked offset arithmetic or a typed decoding error.
- `try_encode` and `try_decode` return `Err` when their respective buffer is
  shorter than `SerializedStruct::SIZE`; they must not partially encode or
  begin decoding in that case.
- The checked methods may use descriptive `anyhow` errors identifying the
  operation, required size, and available size. They shall not include
  serialized contents in errors.
- This requirement does not silently reinterpret malformed or incomplete
  bytes as a valid value.

## Safety and security

- Safe Rust is sufficient; `unsafe` code is not required.
- Byte slices may originate from files or other untrusted sources. Callers must
  use the checked methods when buffer size is not already guaranteed; the raw
  methods retain their existing panic-on-short-buffer precondition.
- Implementations shall not read outside the supplied slice.
- The fixed-width encoding is not self-describing and does not validate
  application-level invariants in decoded values.

## Compatibility

- Existing derive-macro expansions and serialization consumers rely on the
  names and signatures of these traits; this work shall preserve them. Derived
  types implementing `SerializedStruct` shall gain the checked defaults
  without requiring derive macro changes.
- The byte order remains little-endian and primitive byte widths remain
  unchanged.
- Public exposure through the crate root shall not require downstream callers
  to depend on a private implementation module.
- Pointer-sized integer encoding remains architecture-width-dependent.
- `usize` and `isize` are not encodable (`F-RAWENC-DS-004`); records that need
  them implement the traits by hand and choose the stored width.

## Performance and resource use

- Primitive encoding and decoding shall operate directly on the caller's
  buffer without allocating.
- The existing raw methods shall not incur additional checks or error-handling
  overhead because checked methods are separate opt-in calls. Checked calls
  perform a size check and construct an error only on failure.
- No throughput, alignment, or cross-platform persistence guarantee beyond
  the specified primitive representations is imposed.
- The caller owns all input and output buffers; the traits do not retain them.

## Phases

### Phase planning and reflection

| Phase ID | Phase and implementation steps | Dependencies | Completion criteria |
|---|---|---|---|
| `F-RAWENC-P-001` | Confirm public module paths, trait signatures, supported primitive types, and byte/offset semantics against the existing API. | None. | The specified API matches current consumers and its compatibility constraints are explicit. |
| `F-RAWENC-P-002` | Expose the traits and add checked methods with public-API, primitive round-trip, buffer-boundary, and sequential-offset tests. | `F-RAWENC-P-001`. | Downstream-style imports compile; supported values encode/decode correctly, checked calls reject undersized buffers, and raw calls retain their behavior. |
| `F-RAWENC-P-003` | Run targeted tests, formatting, Clippy, and coverage; document results and any remaining uncovered code. | `F-RAWENC-P-002`. | Relevant checks pass and coverage is reported for the raw serialization module without excluding its production code. |
| `F-RAWENC-P-004` | **Coverage:** run the tests with coverage for the touched files and record the results in [Code coverage](#code-coverage). | `F-RAWENC-P-001` to `F-RAWENC-P-003` | Every touched file is measured, and uncovered code is justified. |
| `F-RAWENC-P-005` | **Documentation:** update this document, and the documentation and comments of the touched files. | `F-RAWENC-P-004` | The document matches the implemented behavior and the test results. |

### Current implementation checklist

- [x] `F-RAWENC-P-001` — Confirm raw serialization API contract — Done
- [x] `F-RAWENC-P-002` — Expose traits and add behavior tests — Done
- [x] `F-RAWENC-P-003` — Validate raw serialization API — Done
- [x] `F-RAWENC-P-004` — Coverage of touched files — Done
- [x] `F-RAWENC-P-005` — Documentation update — Done

**Planning reflection (complete before implementation):**

- Confirming the existing signatures and encoding behavior before changing
  exports avoids accidental serialized-format or source-compatibility changes.
- Public import tests and primitive byte tests are independent enough to
  validate API visibility and encoding semantics separately.
- Checked methods provide safer handling for undersized buffers while keeping
  the low-level infallible methods unchanged, so callers select the validation
  cost appropriate to their context.

**Implementation reflection (update as work progresses):**

- `SerializedStruct` now supplies default checked methods. Each validates
  `SIZE` before delegating to the existing raw operation, leaving raw method
  signatures and behavior unchanged.
- Public integration tests exercise all supported primitive types, check
  sequential offsets and buffer boundaries, and verify a derived struct
  inherits the checked methods without derive-macro changes.
- The focused coverage run reports complete coverage for
  `src/serialized_struct/mod.rs`.
- Revision 0.4: `F-RAWENC-P-004` and `F-RAWENC-P-005` were added when this
  document was converted to the current format, and completed on `fa301de`.

## Testing and acceptance criteria

### Tests

No black-box test has been written for this feature: it was completed before
black-box tests became part of the project workflow, and it is verified by the
tests below. One is required before the behavior of this feature changes
again.

| Test ID | Requirement IDs | Description | Success requirements |
|---|---|---|---|
| `F-RAWENC-T-001` | `F-RAWENC-FR-001`, `F-RAWENC-FR-002`, `F-RAWENC-FR-010`, `F-RAWENC-LP-004` | Compile imports of the raw traits and verify existing raw signatures remain available through the public crate path. | The public API imports compile and raw methods remain source-compatible. |
| `F-RAWENC-T-002` | `F-RAWENC-FR-003`, `F-RAWENC-FR-006`, `F-RAWENC-DS-001` | Verify supported primitive values encode to expected little-endian bytes and return the expected width. | Output bytes match little-endian representations and the returned width is correct. |
| `F-RAWENC-T-003` | `F-RAWENC-FR-004`, `F-RAWENC-FR-005`, `F-RAWENC-FR-006`, `F-RAWENC-DS-002` | Decode primitive values sequentially with a shared offset and verify decoding from offset zero. | Decoded values match their originals; offset advances by each encoded width; trailing bytes are ignored by `from_le_bytes_only`. |
| `F-RAWENC-T-004` | `F-RAWENC-FR-007`, `F-RAWENC-DS-003` | Verify primitive `SerializedStruct::SIZE` matches the type width. | `SIZE == size_of::<T>()` for each supported primitive. |
| `F-RAWENC-T-005` | `F-RAWENC-FR-008`, `F-RAWENC-FR-010`, `F-RAWENC-LP-005` | Verify `try_encode` succeeds with adequate or oversized buffers and returns an error for an undersized buffer without changing the raw API. | Adequate buffers contain the expected bytes; undersized buffers return `Err` without partial output mutation. |
| `F-RAWENC-T-006` | `F-RAWENC-FR-009`, `F-RAWENC-FR-010`, `F-RAWENC-LP-005` | Verify `try_decode` for adequate and oversized buffers and reject undersized input. | Valid input decodes correctly, trailing bytes are ignored, and short input returns `Err` rather than panicking. |
| `F-RAWENC-T-007` | `F-RAWENC-FR-007`, `F-RAWENC-FR-008`, `F-RAWENC-FR-009` | Verify a derived `SerializedStruct` retains its generated implementation and inherits the checked methods. | Derived struct encodes and decodes successfully through `try_encode` and `try_decode`. |

#### Test location

| Test ID | File | Test name |
|---|---|---|
| `F-RAWENC-T-001` | `serialized_struct/tests/serialized_struct_raw.rs` | `raw_traits_are_publicly_accessible` |
| `F-RAWENC-T-002` | `serialized_struct/tests/serialized_struct_raw.rs` | `primitive_values_encode_as_little_endian_bytes` |
| `F-RAWENC-T-003` | `serialized_struct/tests/serialized_struct_raw.rs` | `primitive_values_decode_and_advance_offsets` |
| `F-RAWENC-T-004` | `serialized_struct/tests/serialized_struct_raw.rs` | `primitive_serialized_size_matches_type_width` |
| `F-RAWENC-T-005` | `serialized_struct/tests/serialized_struct_raw.rs` | `checked_encode_validates_buffer_size` |
| `F-RAWENC-T-006` | `serialized_struct/tests/serialized_struct_raw.rs` | `checked_decode_validates_buffer_size` |
| `F-RAWENC-T-007` | `serialized_struct/tests/serialized_struct_raw.rs` | `derived_serialized_struct_uses_checked_methods` |

#### Test results

| Test ID | Date of run | Git hash | Status |
|---|---|---|---|
| `F-RAWENC-T-001` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RAWENC-T-002` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RAWENC-T-003` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RAWENC-T-004` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RAWENC-T-005` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RAWENC-T-006` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RAWENC-T-007` | 2026-12-23 | `fa301de` | ✅ Success |

#### Notes

- Latest run (2026-12-23, `fa301de`): `cargo llvm-cov --all-targets
  --all-features` and `cargo test --doc --all-features` in
  `serialized_struct/`. All 16 tests of the crate passed.

#### Warning notes

- None.

### Acceptance criteria

1. The raw traits are publicly accessible through the crate's
   `serialized_struct` module.
2. Their names, signatures, and existing primitive byte format remain
   compatible.
3. Encoding widths, little-endian bytes, decode offsets, and primitive
   `SerializedStruct::SIZE` are covered by tests.
4. `try_encode` and `try_decode` report undersized buffers without changing
   the raw methods or their performance path.
5. Existing derive-macro consumers continue to compile.
6. Applicable tests, formatting, lint, build, and coverage checks pass.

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

None.

## Out of scope

- Changing the existing `encode`, `from_le_bytes_slices`, or
  `from_le_bytes_only` signatures to return `Result`.
- Providing checked offset-based decoding in this iteration; `try_decode`
  validates a complete value from the start of the supplied slice.
- Redesigning behavior for malformed input beyond short-buffer validation.
- Changing derive macro parsing or generated implementations.
- Adding support for unions, enums, strings, collections, or additional
  floating-point formats.
- A built-in portable representation for `usize` and `isize`: rejected in
  revision 0.3 in favor of a compile error.
- Changing the on-disk format used by existing file consumers.
