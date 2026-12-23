---
type: test
short_name: RAWPRIM
status: done
features:
  - ../../../features/single/encode_decode_raw.md
verified_commit: cb52a4e
---

# Primitive value encoding

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** Fixed-width numbers are encoded to and decoded from
  exact little-endian bytes, with checked variants for short buffers.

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

Applications exchange these bytes between machines and store them in files, so
the byte layout and the handling of short buffers must be exact.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```rust
// crate serialized_struct
pub trait EncodeRaw {
    /// Writes the bytes at the start of `data`; returns the number written.
    /// Panics if `data` is too short.
    fn encode(&self, data: &mut [u8]) -> usize;
}
pub trait DecodeRaw {
    /// Decodes at `*offset` and advances `*offset`. Panics if `data` is too short.
    fn from_le_bytes_slices(data: &[u8], offset: &mut usize) -> Self;
    /// Decodes at offset 0; ignores trailing bytes.
    fn from_le_bytes_only(data: &[u8]) -> Self where Self: Sized;
}
pub trait SerializedStruct: DecodeRaw + EncodeRaw {
    const SIZE: usize;
    fn try_encode(&self, data: &mut [u8]) -> anyhow::Result<usize> where Self: Sized;
    fn try_decode(data: &[u8]) -> anyhow::Result<Self> where Self: Sized;
}
// Implemented for u8 u16 u32 u64 u128 i8 i16 i32 i64 i128 f32 f64.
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
  serialized_struct = { path = "<product>/serialized_struct" }
  ```
- **Data:** Given in each case. Each case uses its own temporary folder when it
  needs files. Unless stated otherwise, letters and digits given as file
  content or rows are ASCII bytes.
- **Cleanup:** Remove the package and the temporary folders.

## Test cases

| ID | Requirement IDs | Behavior verified |
|---|---|---|
| `BBT-RAWPRIM-TC-001` | `F-RAWENC-FR-002`, `F-RAWENC-FR-003`, `F-RAWENC-FR-006`, `F-RAWENC-DS-001`, `F-RAWENC-DS-003`, `F-RAWENC-FR-001`, `F-RAWENC-LP-001` | Unsigned and signed integers use little-endian bytes. |
| `BBT-RAWPRIM-TC-002` | `F-RAWENC-FR-006`, `F-RAWENC-DS-001` | Floating-point values use their IEEE 754 little-endian bytes. |
| `BBT-RAWPRIM-TC-003` | `F-RAWENC-FR-007`, `F-RAWENC-DS-003` | `SIZE` is the encoded width. |
| `BBT-RAWPRIM-TC-004` | `F-RAWENC-FR-004`, `F-RAWENC-DS-002`, `F-RAWENC-LP-002` | Sequential decoding advances the offset. |
| `BBT-RAWPRIM-TC-005` | `F-RAWENC-FR-005`, `F-RAWENC-FR-009` | Decoding from the start ignores trailing bytes. |
| `BBT-RAWPRIM-TC-006` | `F-RAWENC-FR-008` | Checked encoding rejects a short buffer without writing. |
| `BBT-RAWPRIM-TC-007` | `F-RAWENC-FR-009`, `F-RAWENC-LP-005` | Checked decoding rejects short input. |
| `BBT-RAWPRIM-TC-008` | `F-RAWENC-DS-004` | `usize` and `isize` are not encodable. |

### `BBT-RAWPRIM-TC-001`

- **Preconditions:** None.
- **Steps:**
  1. Fill a 20-byte buffer with `0xAA`. Encode each value below at its start,
     using a fresh buffer each time: `0x12_u8`; `0x1234_u16`; `0x12345678_u32`;
     `0x0123456789ABCDEF_u64`; `1_u128`; `-2_i8`; `-2_i16`; `-2_i32`; `-2_i64`;
     `-2_i128`.
- **Expected result:** The returned lengths are 1, 2, 4, 8, 16, 1, 2, 4, 8, 16.
  The written bytes are `12`; `34 12`; `78 56 34 12`;
  `EF CD AB 89 67 45 23 01`; `01` followed by fifteen `00`; `FE`; `FE FF`;
  `FE FF FF FF`; `FE` followed by seven `FF`; `FE` followed by fifteen `FF`.
  Every byte after the returned length is still `AA`.

### `BBT-RAWPRIM-TC-002`

- **Preconditions:** None.
- **Steps:**
  1. Encode `1.5_f32` into 4 bytes and `-2.25_f64` into 8 bytes.
  2. Decode both buffers with `from_le_bytes_only`.
- **Expected result:** The bytes are `00 00 C0 3F` and
  `00 00 00 00 00 00 02 C0`. The decoded values are `1.5` and `-2.25`.

### `BBT-RAWPRIM-TC-003`

- **Preconditions:** None.
- **Steps:**
  1. Read `SIZE` for the twelve types in the order
     `u8 u16 u32 u64 u128 i8 i16 i32 i64 i128 f32 f64`.
- **Expected result:** The values are 1, 2, 4, 8, 16, 1, 2, 4, 8, 16, 4, 8.

### `BBT-RAWPRIM-TC-004`

- **Preconditions:** None.
- **Steps:**
  1. Take the bytes `AA 34 12 78 56 34 12 FF`.
  2. Set `offset = 1`. Decode a `u16`, then a `u32`, with
     `from_le_bytes_slices` and the same `offset`.
- **Expected result:** The values are `0x1234` and `0x12345678`. `offset` is 3
  after the first call and 7 after the second. The input bytes are unchanged.

### `BBT-RAWPRIM-TC-005`

- **Preconditions:** None.
- **Steps:**
  1. Decode a `u16` from `34 12 99 99` with `from_le_bytes_only`, then with
     `try_decode`.
- **Expected result:** Both return `0x1234`.

### `BBT-RAWPRIM-TC-006`

- **Preconditions:** None.
- **Steps:**
  1. Call `0x12345678_u32.try_encode` on a 3-byte buffer filled with `AA`.
  2. Call it on a 4-byte buffer, then on a 6-byte buffer filled with `AA`.
- **Expected result:** The first call returns an error and the buffer is still
  `AA AA AA`. The others return `Ok(4)`, write `78 56 34 12`, and leave the
  last two bytes of the 6-byte buffer at `AA`.

### `BBT-RAWPRIM-TC-007`

- **Preconditions:** None.
- **Steps:**
  1. Call `u32::try_decode` on 3 bytes, then on an empty slice.
  2. Call it on `78 56 34 12`.
- **Expected result:** The first two calls return an error and do not panic.
  The last returns `0x12345678`.

### `BBT-RAWPRIM-TC-008`

- **Preconditions:** A second Cargo package with the same dependencies.
- **Steps:**
  1. Compile
     `fn f<T: serialized_struct::SerializedStruct>() {} fn main() { f::<usize>(); }`.
  2. Repeat with `isize`, then with `u64`.
- **Expected result:** Compilation fails for `usize` and for `isize` with an
  error stating that the trait is not implemented. It succeeds for `u64`.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-RAWPRIM-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-RAWPRIM-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-RAWPRIM-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-RAWPRIM-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-RAWPRIM-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-RAWPRIM-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-RAWPRIM-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-RAWPRIM-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- Struct encoding through the derive macro, and the behavior of the unchecked
  methods on short buffers beyond the documented panic.
