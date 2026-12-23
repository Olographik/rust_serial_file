---
type: feature
short_name: RNGINJ
status: done
road_maps: []
verified_commit: 432d32f
---

# Random Generator Injection

- **Date:** 2026-12-23
- **Author:** `Olographik`
- **Revision:** 0.4
- **Short description:** Let callers of the `utils` performance `Tester` inject
  their own random generator, and make `rand` an optional dependency so `utils`
  (and crates depending on it) can build for WebAssembly.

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

`utils` has two modules: `search` (binary and linear search, used by
`rust_serial_file`) and `performance` (timing helpers and `Tester`, which runs
benchmark actions in a random order). Only `performance` uses `rand`:

- `Tester::execute_one_loop` and `Tester::execute_with_rand` take a
  `T: rand::Rng`.
- `Tester::execute` calls `rand::rng()` (OS entropy through `getrandom`).
- `Tester::execute_seeded` builds a `rand::rngs::StdRng`.

Because `rand` is an unconditional dependency, every crate depending on
`utils` pulls `rand` and `getrandom`, which do not build for
`wasm32-unknown-unknown` without extra configuration. Today this blocks the
browser client through `rust_serial_file → utils → rand`.

This document specifies a small random-index trait owned by `utils`, so the
caller injects the generator (a `rand` generator, a browser generator such as
one backed by `crypto.getRandomValues`, a fixed sequence for tests, ...), and
cargo features that make `rand` and the `performance` module optional.

## Revisions

| Revision | Date | Author | Changes |
|---|---|---|---|
| 0.2 | 2026-11-25 | Olographik | Implemented (`F-RNGINJ-P-001` to `F-RNGINJ-P-005`). Modified `F-RNGINJ-FR-004` (no `IndexRng::from_fn`: `FnIndexRng::new` only) and `F-RNGINJ-FR-008` (`search::compare_binary_search` needs both `performance` and `rand`, because it calls `Tester::execute`). Assumptions updated. Decisions confirmed (approval of the document). Checklist, test results, notes, coverage and reflection filled in. |
| 0.3 | 2026-12-23 | `Olographik` | No behavior changed. Moved from `utils/doc/requirements/performance/random_injection.md` and converted to the feature document format: YAML header, unique IDs (`RNG-UTL-FR-…` became `F-RNGINJ-FR-…`, likewise `DS`; `RNG-UTL-RS-…` became `F-RNGINJ-LP-…`; `P-…` and `T-…` became `F-RNGINJ-P-…` and `F-RNGINJ-T-…`). Statements about the workspace that were no longer true were corrected. All tests and the coverage were run again. |
| 0.4 | 2026-12-23 | `Olographik` | No behavior changed. Black-box tests were written in their own documents. The Public API now describes how to build a `Tester` and in which order it runs its actions. |

## Goals and scope

### Goals

- `Tester` accepts any generator implementing a `utils` trait, not only
  `rand::Rng`.
- `utils` builds with no `rand`/`getrandom` in its dependency tree when its
  default features are disabled.
- `rust_serial_file` depends on `utils` without `rand`.
- Existing calls (`execute`, `execute_seeded`, `execute_with_rand(&mut rng)`
  with a `rand` generator) keep compiling with default features.

### Scope

- `utils/src/performance/mod.rs` (`Tester`),
  `utils/src/search/compare_binary_search.rs` (uses `Tester`),
  `utils/src/main.rs`, `utils/Cargo.toml`.
- `rust_serial_file/Cargo.toml` and `rust_python_file/Cargo.toml` dependency
  declarations on `utils`.
- Unchanged: the `search` module API and behavior, `PerfomanceMeasure`,
  `AveragePerformance`, `Action`, `ActionAgent`.

## Assumptions and dependencies

- `rand` 0.10 stays the optional default generator.
- Features of `utils`:
  - `rand` (default): `rand` dependency, adapter for `rand::Rng`,
    `Tester::execute`.
  - `performance` (default): the `performance` module.
  - `search::compare_binary_search` needs both features, since it calls
    `Tester::execute`.
- The `utils` binary (`src/main.rs`) declares
  `required-features = ["performance", "rand"]`.
- Edition 2024.

## Requirements

### Functional requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-RNGINJ-FR-001` | `utils` shall define a public trait `IndexRng` with `fn next_index(&mut self, upper: usize) -> usize` returning a value in `0..upper` (`upper > 0`). | 0.1 |
| `F-RNGINJ-FR-002` | `Tester::execute_with_rand` and `Tester::execute_one_loop` shall accept any `R: IndexRng + ?Sized` instead of `T: rand::Rng`. | 0.1 |
| `F-RNGINJ-FR-003` | With the `rand` feature, every `R: rand::Rng` shall implement `IndexRng` (blanket impl), so `execute_with_rand(&mut rand::rng())` keeps compiling. | 0.1 |
| `F-RNGINJ-FR-004` | `utils` shall provide `FnIndexRng<F>` (built with `FnIndexRng::new`), implementing `IndexRng` for any `F: FnMut(usize) -> usize`, so a caller can inject a closure (for example one calling a JavaScript random source). | 0.2 |
| `F-RNGINJ-FR-005` | `utils` shall provide `SplitMix64`, a dependency-free deterministic generator implementing `IndexRng`, built from a `u64` seed. | 0.1 |
| `F-RNGINJ-FR-006` | `Tester::execute_seeded(seed)` shall be available without the `rand` feature and use `SplitMix64`. | 0.1 |
| `F-RNGINJ-FR-007` | `Tester::execute()` (OS entropy) shall exist only with the `rand` feature. | 0.1 |
| `F-RNGINJ-FR-008` | The `performance` module shall exist only with the `performance` feature, and `search::compare_binary_search` only with both `performance` and `rand`; the rest of `search` (binary, linear, search types) shall always be available. | 0.2 |
| `F-RNGINJ-FR-009` | `rust_serial_file` shall depend on `utils` with `default-features = false`. `rust_python_file` keeps the defaults. | 0.1 |

### Data and serialization

| ID | Requirement | Revision |
|---|---|---|
| `F-RNGINJ-DS-001` | `SplitMix64` shall produce the same sequence for the same seed on every platform (pure 64-bit arithmetic, no `usize` in the state). | 0.1 |
| `F-RNGINJ-DS-002` | `next_index` shall map the 64-bit output to `0..upper` without modulo bias above 2⁻³² (for example Lemire's multiply-shift on a `u64`). | 0.1 |
| `F-RNGINJ-DS-003` | Out-of-range values from an injected generator are a caller bug: `Tester` shall reduce them with `% upper` before indexing rather than panicking on the index. | 0.1 |

### Language and platform requirements

| ID | Requirement | Revision |
|---|---|---|
| `F-RNGINJ-LP-001` | `IndexRng` shall be object safe, so `&mut dyn IndexRng` can be passed. | 0.1 |
| `F-RNGINJ-LP-002` | `cargo build -p utils --no-default-features --target wasm32-unknown-unknown` shall succeed, and `cargo tree -p utils --no-default-features -e normal` shall not list `rand` or `getrandom`. | 0.1 |
| `F-RNGINJ-LP-003` | No `unsafe` code. | 0.1 |

## Public API

```rust
pub mod random {
    pub trait IndexRng {
        /// Returns a value in `0..upper`. `upper` is never 0 when called by `Tester`.
        fn next_index(&mut self, upper: usize) -> usize;
    }

    pub struct SplitMix64 { /* u64 state */ }
    impl SplitMix64 { pub fn new(seed: u64) -> Self; pub fn next_u64(&mut self) -> u64; }
    impl IndexRng for SplitMix64 { /* ... */ }

    pub struct FnIndexRng<F>(F);
    impl<F: FnMut(usize) -> usize> FnIndexRng<F> { pub fn new(f: F) -> Self; }
    impl<F: FnMut(usize) -> usize> IndexRng for FnIndexRng<F> { /* ... */ }

    #[cfg(feature = "rand")]
    impl<R: rand::Rng + ?Sized> IndexRng for R { /* random_range(0..upper) */ }
}

// Module utils::performance
#[cfg(feature = "performance")]
pub trait Action { fn execute(&mut self); /* init and clean have defaults */ }
impl<F: FnMut()> Action for F;

#[cfg(feature = "performance")]
impl ActionAgent {
    pub fn new(agent_name: impl Into<String>, action: Box<dyn Action>) -> Self;
    pub fn count(&self) -> usize;           // number of executions so far
}

#[cfg(feature = "performance")]
pub struct Tester { pub loop_count: usize, pub actions: Vec<ActionAgent> }

#[cfg(feature = "performance")]
impl Tester {
    pub fn new(loop_count: usize) -> Self;
    pub fn add(&mut self, action: ActionAgent) -> &mut Self;
    pub fn execute_one_loop<R: IndexRng + ?Sized>(actions: &mut Vec<&mut ActionAgent>, rng: &mut R);
    pub fn execute_with_rand<R: IndexRng + ?Sized>(&mut self, rng: &mut R);
    pub fn execute_seeded(&mut self, seed: u64);
    #[cfg(feature = "rand")]
    pub fn execute(&mut self);
}
```

`execute_one_loop` runs every given action once, in the order of the drawn
indices among the actions not run yet, and empties the list.
`execute_with_rand`, `execute_seeded`, and `execute` repeat such loops until
every action has run `loop_count` times.

Note: a blanket `impl<R: rand::Rng> IndexRng for R` and a blanket impl for
closures would overlap for the compiler, which is why closures go through the
`FnIndexRng` wrapper.

## Errors and failure behavior

- `next_index` is infallible. An injected generator that cannot produce a
  value must handle it itself (for example fall back to a seeded generator).
- An out-of-range result is reduced, not reported (`F-RNGINJ-DS-003`).
- `upper == 0` is never passed by `Tester`; other callers get an unspecified
  value and implementations may panic. `SplitMix64` shall panic with a clear
  message on `upper == 0`.

## Safety and security

- None: no `unsafe` code is allowed.
- The generators are for benchmark ordering only and are not
  cryptographically secure; this shall be stated in the doc comments.

## Compatibility

- Source compatible with default features for `execute`,
  `execute_with_rand(&mut <rand generator>)` and `execute_one_loop`.
- Behavior change: `execute_seeded(seed)` produces a different action order
  than today for the same seed (`StdRng` → `SplitMix64`). It only affects the
  order of benchmark actions, not measured results.
- Crates that use `utils::performance` with `default-features = false` must
  enable the `performance` feature.

## Performance and resource use

- `SplitMix64` is a few arithmetic operations per call; negligible next to
  the measured actions.
- Non-goal: changing measurement precision or the timing source.

## Phases

### Phase planning and reflection

| Phase ID | Phase and implementation steps | Dependencies | Completion criteria |
|---|---|---|---|
| `F-RNGINJ-P-001` | **Trait and generators:** add `utils::random` with `IndexRng`, `SplitMix64`, `FnIndexRng`, and the `rand` blanket impl behind the feature. | None | Unit tests `F-RNGINJ-T-001` to `F-RNGINJ-T-004` pass. |
| `F-RNGINJ-P-002` | **Tester:** switch `Tester` to `IndexRng`, move `execute_seeded` to `SplitMix64`, gate `execute` on `rand`. | `F-RNGINJ-P-001` | Existing performance test and `compare_binary_search` still pass; `F-RNGINJ-T-005`, `F-RNGINJ-T-006` pass. |
| `F-RNGINJ-P-003` | **Features and dependents:** add `rand` and `performance` features, `required-features` on the binary, set `default-features = false` in `rust_serial_file`. | `F-RNGINJ-P-002` | `F-RNGINJ-T-007` and `F-RNGINJ-T-008` pass; `rust_serial_file` and `rust_python_file` tests pass. |
| `F-RNGINJ-P-004` | **Coverage:** run the tests with coverage for the touched files only and record the results in [Code coverage](#code-coverage). | `F-RNGINJ-P-001` to `F-RNGINJ-P-003` | Coverage is measured for every touched file, the results are recorded, and any uncovered code is justified. |
| `F-RNGINJ-P-005` | **Documentation:** update this document and the code comments of the touched files. | `F-RNGINJ-P-004` | The document matches the implemented behavior and test results; public items in the touched files have up-to-date doc comments. |

### Current implementation checklist

- [x] `F-RNGINJ-P-001` — IndexRng trait and generators — Done
- [x] `F-RNGINJ-P-002` — Tester uses injected generator — Done
- [x] `F-RNGINJ-P-003` — Cargo features and dependents — Done
- [x] `F-RNGINJ-P-004` — Coverage of touched files — Done
- [x] `F-RNGINJ-P-005` — Documentation update — Done

**Planning reflection (complete before implementation):**

- The trait is needed before `Tester` can change, and features can only be
  gated once nothing outside the gate uses `rand`, hence this order.
- Each phase leaves the crate building with default features.
- Risk: the existing `test_simple_performance` test asserts timing windows of
  1 ms and is flaky on loaded machines; it is not changed by this work.
- Confirmed with the approval of the document (2026-11-25): the
  `execute_seeded` sequence change; gating the whole `performance` module (it
  also uses `SystemTime::now`, which panics on `wasm32-unknown-unknown`).

**Implementation reflection (update as work progresses):**

- Implemented on 2026-11-25; no phase added or reordered.
- A forwarding `impl IndexRng for &mut R` was tried and removed: `rand`
  already implements `Rng` for `&mut R`, so it overlapped with the `rand`
  blanket impl. It is not needed, since `Tester` takes `&mut R` with
  `R: ?Sized`.
- `IndexRng::from_fn` was dropped from `F-RNGINJ-FR-004`: a provided trait
  method returning `FnIndexRng` would add nothing over `FnIndexRng::new`.
- `compare_binary_search` calls `Tester::execute` (OS entropy), so it was
  gated on `rand` as well as `performance` (`F-RNGINJ-FR-008` modified) rather
  than switched to a seeded order, which would have changed what it measures.
- The SplitMix64 reference values in `F-RNGINJ-T-001` were checked against an
  independent Python implementation of the published algorithm.
- `F-RNGINJ-P-004`: the old timing helpers in `performance/mod.rs` (`Display`
  impls, `AveragePerformance::add` and `restart`, the error branches for a
  clock going backwards) had no tests. One test was added for them
  (`measures_record_display_and_skip_backward_clocks`) to bring the touched
  file to full line coverage; it is not linked to a requirement.

## Testing and acceptance criteria

### Tests

Unit and integration tests. The black-box tests of this feature have their own
documents.

| Test ID | Requirement IDs | Description | Success requirements |
|---|---|---|---|
| `F-RNGINJ-T-001` | `F-RNGINJ-FR-005`, `F-RNGINJ-DS-001` | `SplitMix64::new(seed).next_u64()` against published reference values. | Values equal the reference sequence. |
| `F-RNGINJ-T-002` | `F-RNGINJ-FR-001`, `F-RNGINJ-DS-002` | Draw 100 000 `next_index(7)` from `SplitMix64`. | All values in `0..7`; every value appears. |
| `F-RNGINJ-T-003` | `F-RNGINJ-FR-004`, `F-RNGINJ-LP-001` | `FnIndexRng` with a closure returning a fixed sequence, used through `&mut dyn IndexRng`. | Returns the closure's values. |
| `F-RNGINJ-T-004` | `F-RNGINJ-FR-003` | `next_index` on a seeded `StdRng` (feature `rand`). | Values in range; compiles via blanket impl. |
| `F-RNGINJ-T-005` | `F-RNGINJ-FR-002`, `F-RNGINJ-DS-003` | `Tester` with a `FnIndexRng` always returning `0`, then one returning out-of-range values. | Every action runs `loop_count` times in the injected order; no panic. |
| `F-RNGINJ-T-006` | `F-RNGINJ-FR-006` | Two `execute_seeded(42)` runs record their action order. | Same order both times. |
| `F-RNGINJ-T-007` | `F-RNGINJ-FR-007`, `F-RNGINJ-FR-008`, `F-RNGINJ-LP-002` | `cargo build --no-default-features` (native and `wasm32-unknown-unknown`), `cargo tree` check, `cargo build --features performance --no-default-features`. | Builds succeed; no `rand`/`getrandom` without the feature. |
| `F-RNGINJ-T-008` | `F-RNGINJ-FR-009` | `cargo tree -p rust_serial_file -e normal`. | `rand` and `getrandom` absent. |

#### Test location

| Test ID | File | Test name |
|---|---|---|
| `F-RNGINJ-T-001` | `utils/src/random.rs` | `splitmix_reference_values` |
| `F-RNGINJ-T-002` | `utils/src/random.rs` | `splitmix_index_in_range` |
| `F-RNGINJ-T-003` | `utils/src/random.rs` | `fn_index_rng_returns_closure_values` |
| `F-RNGINJ-T-004` | `utils/src/random.rs` | `rand_generator_is_index_rng` |
| `F-RNGINJ-T-005` | `utils/src/performance/mod.rs` | `tester_uses_injected_generator` |
| `F-RNGINJ-T-006` | `utils/src/performance/mod.rs` | `seeded_execution_is_reproducible` |
| `F-RNGINJ-T-007` | Shell check (documented command) | `no-default-features builds` |
| `F-RNGINJ-T-008` | Shell check (documented command) | `rust_serial_file dependency tree` |

#### Test results

| Test ID | Date of run | Git hash | Status |
|---|---|---|---|
| `F-RNGINJ-T-001` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RNGINJ-T-002` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RNGINJ-T-003` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RNGINJ-T-004` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RNGINJ-T-005` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RNGINJ-T-006` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RNGINJ-T-007` | 2026-12-23 | `fa301de` | ✅ Success |
| `F-RNGINJ-T-008` | 2026-12-23 | `fa301de` | ✅ Success |

#### Notes

- Latest run (2026-12-23, `fa301de`): `cargo llvm-cov` and `cargo test --doc`
  in `utils/`. All 56 tests of the crate passed. The feature combinations, the
  `wasm32-unknown-unknown` builds, and the `cargo tree` checks of
  `F-RNGINJ-T-007` and `F-RNGINJ-T-008` were repeated.
- `F-RNGINJ-T-001` to `F-RNGINJ-T-006`: `cargo test` in `utils/` with default
  features (55 unit tests and 1 doc test pass), and with
  `--no-default-features`, `--no-default-features --features performance` and
  `--no-default-features --features rand` (`F-RNGINJ-T-004` runs only with
  `rand`; `F-RNGINJ-T-005` and `F-RNGINJ-T-006` only with `performance`).
- `F-RNGINJ-T-007`: `cargo build --no-default-features --target
  wasm32-unknown-unknown` and the same with `--features performance` succeed;
  `cargo tree --no-default-features -e normal` lists `utils` alone, and with
  `--features performance` it lists no `rand`. `cargo run --release` (default
  features) still runs the search comparison.
- `F-RNGINJ-T-008`: `cargo tree -e normal` in `rust_serial_file/` shows `utils`
  without `rand` or `getrandom`; `rust_serial_file` (202 tests) and
  `rust_python_file` (7 tests) pass.
- `test_simple_performance` (existing, not changed) failed once out of five
  runs under `cargo llvm-cov`: the 100 ms sleep averaged 101 ms, outside its
  1 ms window. It passed in the other runs and in every plain `cargo test`.
  This is the flaky timing test noted in the planning reflection; it is not
  in the tests of this document.
- `cargo clippy --all-targets` reports 23 warnings, the same count as before
  this work, all in code it did not change (`search/*.rs` and the old timing
  helpers); none in `random.rs` or the changed `Tester` methods.

#### Warning notes

- None.

### Acceptance criteria

1. A caller can run `Tester` with a generator of its choice.
2. `utils --no-default-features` and `rust_serial_file` have no `rand` in
   their dependency tree.
3. Existing default-feature users compile unchanged.
4. `cargo fmt`, `cargo clippy`, build and tests pass.

## Code coverage

### Current coverage results

- **Tool and command:** `cargo llvm-cov --all-targets --summary-only`
  (`cargo-llvm-cov` 0.9.2) in `utils/`. Branch coverage is `N/A` because it
  needs a nightly compiler.
- **Date of run:** 2026-12-23
- **Git hash:** `fa301de`

| File name | Function coverage | Line coverage | Region coverage | Branch coverage |
|---|---|---|---|---|
| `utils/src/performance/mod.rs` | 100.00% (39/39) | 100.00% (232/232) | 99.73% (363/364) | N/A |
| `utils/src/random.rs` | 100.00% (13/13) | 100.00% (71/71) | 100.00% (110/110) | N/A |

### Coverage notes

- **`utils/src/performance/mod.rs`:** one region is uncovered, the error
  path of the `?` after `write!` in `impl Display for Tester` (line 256). It
  only runs when the formatter itself fails, which a `String` or standard
  output never does in tests. No plan to cover it. Branch coverage is `N/A`
  (needs a nightly toolchain).

## Out of scope

- Injecting the clock: `PerfomanceMeasure` uses `SystemTime::now()`, which
  panics on `wasm32-unknown-unknown`. Gating the module is enough for the
  current need; a `Clock` trait can be added later if benchmarks must run in
  the browser. Decision: Olographik.
- Cryptographically secure randomness.
- Moving `performance` to its own crate or to dev-dependencies only.
