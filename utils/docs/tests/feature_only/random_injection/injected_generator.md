---
type: test
short_name: INJGEN
status: done
features:
  - ../../../features/single/random_injection.md
verified_commit: cb52a4e
---

# Injected random generators

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.1
- **Short description:** A benchmark `Tester` runs its actions in the order
  given by the generator the caller supplies, and the crate works without
  `rand`.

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

Users who build for WebAssembly, or who need a reproducible order, must be able
to supply their own source of randomness.

This document is sufficient to run the test. The runner uses the public
interface only, and does not open the implementation source, the feature
documents, or existing tests.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|

## Interface under test

```rust
// crate utils, module random
pub trait IndexRng { fn next_index(&mut self, upper: usize) -> usize; } // in 0..upper
impl SplitMix64 { pub fn new(seed: u64) -> Self; pub fn next_u64(&mut self) -> u64; }
impl IndexRng for SplitMix64;                 // panics if upper == 0
impl<F: FnMut(usize) -> usize> FnIndexRng<F> { pub fn new(f: F) -> Self; }
impl<F: FnMut(usize) -> usize> IndexRng for FnIndexRng<F>;
// feature `rand` (default): every rand::Rng implements IndexRng (rand 0.10)

// crate utils, module performance, feature `performance` (default)
impl ActionAgent {
    pub fn new(agent_name: impl Into<String>, action: Box<dyn Action>) -> Self;
    pub fn count(&self) -> usize;             // number of executions so far
}
// Any `FnMut()` closure implements Action.
pub struct Tester { pub loop_count: usize, pub actions: Vec<ActionAgent> }
impl Tester {
    pub fn new(loop_count: usize) -> Self;
    pub fn add(&mut self, action: ActionAgent) -> &mut Self;
    pub fn execute_with_rand<R: IndexRng + ?Sized>(&mut self, rng: &mut R);
    pub fn execute_seeded(&mut self, seed: u64);
    pub fn execute(&mut self);                // only with feature `rand`
}
// Each loop runs every action once: the generator is asked for an index among
// the actions not run yet in this loop, in the order they were added. Loops
// repeat until every action has run `loop_count` times.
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
  utils = { path = "<product>/utils" }
  rand = "0.10"
  ```
- **Data:** Given in each case. Each case uses its own temporary folder when it
  needs files. Unless stated otherwise, letters and digits given as file
  content or rows are ASCII bytes.
- **Cleanup:** Remove the package and the temporary folders.

## Test cases

| ID | Requirement IDs | Behavior verified |
|---|---|---|
| `BBT-INJGEN-TC-001` | `F-RNGINJ-FR-001`, `F-RNGINJ-FR-002`, `F-RNGINJ-FR-004` | The injected closure decides the order. |
| `BBT-INJGEN-TC-002` | `F-RNGINJ-LP-001` | A generator can be passed as a trait object. |
| `BBT-INJGEN-TC-003` | `F-RNGINJ-DS-003` | An out-of-range index is reduced. |
| `BBT-INJGEN-TC-004` | `F-RNGINJ-FR-005`, `F-RNGINJ-DS-001` | `SplitMix64` produces the published sequence. |
| `BBT-INJGEN-TC-005` | `F-RNGINJ-FR-001`, `F-RNGINJ-DS-002` | `SplitMix64` indices are in range and balanced. |
| `BBT-INJGEN-TC-006` | `F-RNGINJ-FR-005` | An empty range is refused. |
| `BBT-INJGEN-TC-007` | `F-RNGINJ-FR-006` | A seeded run is reproducible. |
| `BBT-INJGEN-TC-008` | `F-RNGINJ-FR-003` | A `rand` generator is accepted. |
| `BBT-INJGEN-TC-009` | `F-RNGINJ-FR-007`, `F-RNGINJ-FR-008`, `F-RNGINJ-LP-002` | The crate works without `rand`. |
| `BBT-INJGEN-TC-010` | `F-RNGINJ-FR-009` | The file library does not pull `rand`. |

### `BBT-INJGEN-TC-001`

- **Preconditions:** Three actions `a`, `b`, `c`, added in that order; each
  appends its name to a shared log (`Rc<RefCell<Vec<&str>>>`).
- **Steps:**
  1. Create `Tester::new(2)` and run
     `execute_with_rand(&mut FnIndexRng::new(|_| 0))`.
  2. With new actions and `Tester::new(1)`, run it with
     `FnIndexRng::new(|upper| upper - 1)`.
- **Expected result:** The first log is `a b c a b c`. The second log is
  `c b a`.

### `BBT-INJGEN-TC-002`

- **Preconditions:** The actions of the first case.
- **Steps:**
  1. Run `Tester::new(1)` with
     `let r: &mut dyn IndexRng = &mut FnIndexRng::new(|_| 0); tester.execute_with_rand(r);`.
- **Expected result:** It compiles and the log is `a b c`.

### `BBT-INJGEN-TC-003`

- **Preconditions:** The actions of the first case.
- **Steps:**
  1. Run `Tester::new(1)` with `FnIndexRng::new(|_| 4)`.
- **Expected result:** It does not panic. The log is `b a c`, because 4 modulo
  3 is 1, then 4 modulo 2 is 0, then 4 modulo 1 is 0. Each action has `count()`
  equal to 1.

### `BBT-INJGEN-TC-004`

- **Preconditions:** None.
- **Steps:**
  1. Create `SplitMix64::new(1234567)` and call `next_u64` five times.
- **Expected result:** The values are 6457827717110365317, 3203168211198807973,
  9817491932198370423, 4593380528125082431, 16408922859458223821.

### `BBT-INJGEN-TC-005`

- **Preconditions:** None.
- **Steps:**
  1. Create `SplitMix64::new(42)` and call `next_index(7)` 100 000 times,
     counting each value.
  2. Call `next_index(1)`.
- **Expected result:** Every value is between 0 and 6. Each of the seven values
  occurs between 13 000 and 15 500 times. The last call returns 0.

### `BBT-INJGEN-TC-006`

- **Preconditions:** None.
- **Steps:**
  1. Call `SplitMix64::new(0).next_index(0)` in `std::panic::catch_unwind`.
- **Expected result:** It panics.

### `BBT-INJGEN-TC-007`

- **Preconditions:** The actions of the first case, new for each run.
- **Steps:**
  1. Run `Tester::new(20)` with `execute_seeded(42)` twice, then with
     `execute_seeded(43)`.
- **Expected result:** Each log has 60 entries. The first two logs are equal.
  The third differs.

### `BBT-INJGEN-TC-008`

- **Preconditions:** The actions of the first case and the crate `rand` 0.10.
- **Steps:**
  1. Run `Tester::new(3)` with `execute_with_rand(&mut rand::rng())`, then
     another with `execute()`.
- **Expected result:** Both compile. Every action has `count()` equal to 3.

### `BBT-INJGEN-TC-009`

- **Preconditions:** A separate package that depends on `utils` with
  `default-features = false`, and the target `wasm32-unknown-unknown`.
- **Steps:**
  1. Call `utils::random::SplitMix64::new(1).next_u64()` in `src/lib.rs` and
     run `cargo build`, then `cargo build --target wasm32-unknown-unknown`.
  2. Run `cargo tree -e normal`.
  3. Add `use utils::performance::Tester;` and run `cargo build`.
  4. Enable the feature `performance` and run `cargo build`, then add a call to
     `Tester::new(1).execute()` and run it again.
- **Expected result:** The two builds of the first step succeed. The tree
  contains neither `rand` nor `getrandom`. The build of the third step fails
  because the module does not exist. In the last step, the first build succeeds
  and the second fails because `execute` does not exist.

### `BBT-INJGEN-TC-010`

- **Preconditions:** A separate package that depends on `rust_serial_file`
  only.
- **Steps:**
  1. Run `cargo tree -e normal`.
- **Expected result:** No line contains `rand` or `getrandom`.

## Test results

Latest run of each case: ✅ **Passed**, ❌ **Failed**, or ⏳ **Not run**. Use
`—` when there is no date or hash.

| ID | Date of run | Git hash | Status |
|---|---|---|---|
| `BBT-INJGEN-TC-001` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-INJGEN-TC-002` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-INJGEN-TC-003` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-INJGEN-TC-004` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-INJGEN-TC-005` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-INJGEN-TC-006` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-INJGEN-TC-007` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-INJGEN-TC-008` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-INJGEN-TC-009` | 2026-12-23 | `cb52a4e` | ✅ Passed |
| `BBT-INJGEN-TC-010` | 2026-12-23 | `cb52a4e` | ✅ Passed |

## Run notes

For the latest run: the environment, whether it was isolated, the project
files opened by the runner, and the observed result of each failed case.

- Environment: Linux x86_64, Rust 1.97.0.
- Isolated: run by a separate agent on a copy of the product without its
  documents and existing tests.
- Project files opened: this document only.
- Compiler errors showed the runner the two first lines of the `utils` crate
  and the public signature of `execute_seeded`; it opened no source file.
- Failed cases: none.

## Out of scope

- The accuracy of the measured durations, and the quality of the randomness for
  any purpose other than ordering actions.
