---
type: test
short_name: PYMODULE
status: done
features:
  - ../../../features/single/example.md
verified_commit: cb52a4e
---

# Python module

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** Python programs create, read, search, and modify a
  record file through the compiled module.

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

The module shows how to use the file library from Python, and its files must be
readable by the other languages.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```python
# module rust_python_file
class ExamplStruct:
    index: int                                  # 0 to 2**64 - 1
    def __new__(cls, index: int) -> ExamplStruct: ...

class PyExampleFile:
    def __new__(cls, file_name: str, read_only: bool) -> PyExampleFile: ...
    def read_at(self, index: int) -> Optional[ExamplStruct]: ...
    def find_by_index(self, index: int) -> PyPosition: ...   # records sorted by index
    def write(self, value: ExamplStruct) -> None: ...        # append
    def write_at(self, position: PyPosition, value: ExamplStruct) -> None: ...
    def item_count(self) -> int: ...

class PyPosition:
    def __new__(cls, index: int) -> PyPosition: ...
    def index(self) -> int: ...

# Failures raise TypeError. A record is 8 bytes: `index`, little-endian.
```

## Setup

- **Environment:** Linux, a stable Rust toolchain (1.89 or later), Python 3.12 or
  later with its development library, and pytest.
- **Product:** In the folder `rust_python_file` of the product, run
  `cargo build --release --features extension-module`. Copy
  `target/release/librust_python_file.so` to a new empty folder as
  `rust_python_file.so`, and put this folder first on `PYTHONPATH`.
  `import rust_python_file` must then succeed.
- **Data:** Each case creates its files in its own temporary folder (pytest
  `tmp_path`). To create a file with given values, write each value as 8
  little-endian bytes with Python.
- **Cleanup:** Remove the folder that holds the module, and the temporary
  folders.

## Test cases

| ID | Requirement IDs | Behavior verified |
|---|---|---|
| `BBT-PYMODULE-TC-001` | `F-PYEX-FR-001`, `F-PYEX-FR-002`, `F-PYEX-FR-004`, `F-PYEX-FR-007`, `F-PYEX-DS-001` | Records are written and reread. |
| `BBT-PYMODULE-TC-002` | `F-PYEX-FR-001`, `F-PYEX-DS-002` | An existing file is preserved. |
| `BBT-PYMODULE-TC-003` | `F-PYEX-FR-005`, `F-PYEX-FR-009` | A record is replaced or added at the end. |
| `BBT-PYMODULE-TC-004` | `F-PYEX-FR-003`, `F-PYEX-FR-008` | Searching returns the nearest position. |
| `BBT-PYMODULE-TC-005` | `F-PYEX-FR-006` | A read-only file cannot be changed. |
| `BBT-PYMODULE-TC-006` | `F-PYEX-FR-001` | Opening failures are explained. |
| `BBT-PYMODULE-TC-007` | `F-PYEX-FR-008` | A position holds its index. |

### `BBT-PYMODULE-TC-001`

- **Preconditions:** A missing path `p`.
- **Steps:**
  1. `f = PyExampleFile(p, False)`; read `item_count()`; write
     `ExamplStruct(120)` and `ExamplStruct(258)`; read both with `read_at`,
     then `read_at(2)`. Delete `f` and read the bytes of the file.
- **Expected result:** The count is 0. The values of `index` are 120 and 258,
  and `read_at(2)` is `None`. The bytes are
  `78 00 00 00 00 00 00 00 02 01 00 00 00 00 00 00`.

### `BBT-PYMODULE-TC-002`

- **Preconditions:** The file of the first case, with 3 bytes added at its end.
- **Steps:**
  1. Open it with `False`, read `item_count()` and `read_at(0).index`, and
     delete the object.
- **Expected result:** The count is 2 and the value is 120. The file is 19
  bytes long.

### `BBT-PYMODULE-TC-003`

- **Preconditions:** A new file with the values 1, 2.
- **Steps:**
  1. `write_at(PyPosition(0), ExamplStruct(10))`,
     `write_at(PyPosition(2), ExamplStruct(30))`, then
     `write_at(PyPosition(4), ExamplStruct(50))`.
- **Expected result:** The values are 10, 2, 30. The last call raises
  `TypeError` whose message starts with `Could not write in the file`. The
  count is 3.

### `BBT-PYMODULE-TC-004`

- **Preconditions:** A new file with the values 10, 20, 30, and an empty file.
- **Steps:**
  1. Call `find_by_index` for 20, 25, 5, and 40, and read `.index()`. Call it
     for 5 on the empty file.
- **Expected result:** The positions are 1, 1, 0, 2, and 0.

### `BBT-PYMODULE-TC-005`

- **Preconditions:** A file with the value 1.
- **Steps:**
  1. Open it with `True`. Call `write` and `write_at(PyPosition(0), ..)`. Read
     `read_at(0).index`.
- **Expected result:** Both calls raise `TypeError` with a message saying that
  the file is read-only. The value is 1 and the bytes are unchanged.

### `BBT-PYMODULE-TC-006`

- **Preconditions:** A missing path.
- **Steps:**
  1. `PyExampleFile(missing, True)`.
- **Expected result:** It raises `TypeError` whose message starts with
  `Could not open the file` and contains the path. No file is created.

### `BBT-PYMODULE-TC-007`

- **Preconditions:** None.
- **Steps:**
  1. `PyPosition(7).index()`.
- **Expected result:** It returns 7.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-PYMODULE-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-PYMODULE-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-PYMODULE-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-PYMODULE-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-PYMODULE-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-PYMODULE-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-PYMODULE-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0, Python 3.13.18, pytest 9.1.1.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Failed cases: none.

## Out of scope

- The function `make_buffer`, the Windows build scripts, and use from several
  Python threads.
