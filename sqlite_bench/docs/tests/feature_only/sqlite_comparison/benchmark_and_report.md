---
type: test
short_name: BENCHREP
status: done
features:
  - ../../../features/single/sqlite_comparison.md
verified_commit: cb52a4e
---

# Benchmark run and report

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** The benchmarks run on both storages for the requested
  sizes, and the report compares them.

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

The published comparison is only useful if both sides are measured under the
same conditions and anyone can repeat it.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```bash
# Run in the sqlite_bench folder of the product.
cargo bench --bench compare -- [filter]
cargo run --release --bin sqlite_bench_report -- [criterion dir] [output file]

# Environment variables
SQLITE_BENCH_SIZES=1000,100000   only these record counts (benchmarks and report)
SQLITE_BENCH_LARGE=1             add 10 000 000 records to the default counts
SQLITE_BENCH_DIR=<dir>           folder for the benchmark files

# Benchmark names: {operation}/{storage}[_{profile}]/{record count}
#   write operations, profiles fast and durable: append_one, append_batch,
#     update, insert_remove, named_append, named_update
#   read operations, no profile: scan, random_read, search_hit, search_miss,
#     range, open, named_scan
#   storages: struct_file and sqlite; for named_*: struct_blob_file and sqlite
# Results are written to $CARGO_TARGET_DIR/criterion.
# Report: Markdown table `Operation | Records | Profile | StructFile | SQLite |
# Ratio`, where Ratio is the SQLite time divided by the StructFile time, a table
# of file sizes, and the environment.
```

## Setup

- **Environment:** Linux, a stable Rust toolchain (1.89 or later), a C
  compiler, and 2 GiB of free disk space.
- **Product:** The folder `sqlite_bench` of the product. Run every command in it.
  Nothing has to be built beforehand. Set `CARGO_TARGET_DIR` to a new empty
  folder outside the product, so earlier results are not used.
- **Data:** The benchmarks generate their own records.
- **Cleanup:** Remove the folders created for the test.

## Test cases

| ID | Requirement IDs | Behavior verified |
|---|---|---|
| `BBT-BENCHREP-TC-001` | `F-SQLCMP-FR-004`, `F-SQLCMP-FR-005`, `F-SQLCMP-FR-006`, `F-SQLCMP-FR-007`, `F-SQLCMP-FR-008`, `F-SQLCMP-FR-009`, `F-SQLCMP-FR-010`, `F-SQLCMP-FR-011`, `F-SQLCMP-FR-012`, `F-SQLCMP-FR-014`, `F-SQLCMP-FR-016`, `F-SQLCMP-FR-017`, `F-SQLCMP-DS-001` | Every benchmark runs on both storages. |
| `BBT-BENCHREP-TC-002` | `F-SQLCMP-FR-013`, `F-SQLCMP-FR-015`, `F-SQLCMP-LP-004` | The report compares the storages. |
| `BBT-BENCHREP-TC-003` | `F-SQLCMP-FR-017` | One group can be run alone. |
| `BBT-BENCHREP-TC-004` | `F-SQLCMP-FR-017`, `F-SQLCMP-DS-004` | The files are placed and removed. |
| `BBT-BENCHREP-TC-005` | `F-SQLCMP-FR-015` | Missing results are explained. |
| `BBT-BENCHREP-TC-006` | `F-SQLCMP-LP-001` | The crate is not used by the others. |

### `BBT-BENCHREP-TC-001`

- **Preconditions:** None.
- **Steps:**
  1. Run `SQLITE_BENCH_SIZES=1000 cargo bench --bench compare -- --quick`.
  2. List the benchmark names in the output.
- **Expected result:** The command succeeds. There are 38 names, all ending in
  `/1000`: each of the 6 write operations with 2 storages and 2 profiles, and
  each of the 7 read operations with 2 storages.

### `BBT-BENCHREP-TC-002`

- **Preconditions:** The results of the first case.
- **Steps:**
  1. Run
     `SQLITE_BENCH_SIZES=1000 cargo run --release --bin sqlite_bench_report -- $CARGO_TARGET_DIR/criterion $OUT/summary.md`,
     where `$OUT` is an existing empty folder. Read the file.
- **Expected result:** The command succeeds. The table has 19 rows for 1000
  records: one per write operation and profile, one per read operation. Each
  has both times and a ratio equal to their quotient, to the displayed
  precision. The file sizes show 24 bytes per record for `StructFile` samples.
  The environment gives the Rust version, the SQLite version, the operating
  system, and the processor.

### `BBT-BENCHREP-TC-003`

- **Preconditions:** None.
- **Steps:**
  1. Run
     `SQLITE_BENCH_SIZES=1000 cargo bench --bench compare -- --quick scan/`.
- **Expected result:** Only names that contain `scan/` are measured:
  `scan/struct_file/1000`, `scan/sqlite/1000`,
  `named_scan/struct_blob_file/1000`, and `named_scan/sqlite/1000`.

### `BBT-BENCHREP-TC-004`

- **Preconditions:** An empty folder `$FILES`.
- **Steps:**
  1. Run the command of the previous case with `SQLITE_BENCH_DIR=$FILES`, and
     list `$FILES` once per second while it runs and once at the end.
- **Expected result:** At least one listing made during the run shows an entry.
  At the end the folder is empty.

### `BBT-BENCHREP-TC-005`

- **Preconditions:** An empty folder `$EMPTY` and a path `$OUT/none.md` that
  does not exist.
- **Steps:**
  1. Run
     `cargo run --release --bin sqlite_bench_report -- $EMPTY/missing $OUT/none.md`.
- **Expected result:** The command fails, its message mentions `cargo bench`,
  and `none.md` does not exist.

### `BBT-BENCHREP-TC-006`

- **Preconditions:** None.
- **Steps:**
  1. Run `cargo tree -e normal` in the folders `rust_serial_file` and
     `rust_python_file` of the product.
- **Expected result:** No line contains `sqlite_bench` or `rusqlite`.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-BENCHREP-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BENCHREP-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BENCHREP-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BENCHREP-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BENCHREP-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-BENCHREP-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0, SQLite 3.54.1.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- The reported ratios come from the unrounded times. They were accepted when
  they are possible given the rounding of the displayed times.
- Failed cases: none.

## Out of scope

- The measured times themselves, which depend on the machine, and the default
  record counts, which take about 15 minutes.
