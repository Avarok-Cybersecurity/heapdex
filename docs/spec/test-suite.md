# The target's test suite (for running it against heapdex via a shim)

Pinned to git tag **`2.7.0`** = commit **`0c76fb8fe75e4457f16f8e6c8e86508d1a89ba1d`** of
github.com/garro95/priority-queue. I read only file names, sizes, the `use`/`mod`/`cfg`
lines and the CI workflow files; no test bodies.

## Files

| Path | Kind | Size | `#[test]` fns | Uses non-public items? |
|---|---|---|---|---|
| `tests/priority_queue.rs` | integration test crate | 1347 lines | 48 | **No** (integration tests are separate crates; imports are public paths only) |
| `tests/double_priority_queue.rs` | integration test crate | 1532 lines | 51 | **No** (same reason) |
| `test-nostd/` (`Cargo.toml`, `src/lib.rs`) | workspace member crate `test-nostd`, `publish = false`, edition 2018 | — | build-only | **No** (depends on the crate by path with `default-features = false`, plus `twox-hash 1.5` no-default) |
| `benches/priority_queue.rs` | bench file (nightly `cargo bench`; the README's numbers) | — | — | not inspected |
| doc tests in the rendered docs | doctests of the upstream crate | — | — | public API only, but they run as part of the upstream crate, not via a shim |
| `src/**` `#[cfg(test)]` modules, if any | unit tests | — | — | not inspected (clean-room rule); cannot be run against heapdex anyway |

Raw URLs (fetch at CI time, pinned by commit):
`https://raw.githubusercontent.com/garro95/priority-queue/0c76fb8fe75e4457f16f8e6c8e86508d1a89ba1d/tests/priority_queue.rs`
and `…/tests/double_priority_queue.rs`.

## Structure visible from `mod`/`cfg` lines

Each test file has three top-level modules:

| Module | Gate | Notes |
|---|---|---|
| `pqueue_tests` / `doublepq_tests` | `#[cfg(feature = "std")]` + `#[cfg(test)]` | starts with `pub use priority_queue::PriorityQueue;` / `pub use priority_queue::DoublePriorityQueue;` |
| `serde_tests_basics` | `#[cfg(all(feature = "serde", test))]` | uses `serde_test::{assert_tokens, Token}`; with `not(feature = "std")` it switches to `core::hash::BuildHasherDefault<twox_hash::XxHash64>` as the hasher |
| `serde_tests_custom_structs` | `#[cfg(all(feature = "serde", test))]` | imports `serde::{Deserialize, Serialize}`, `uuid::Uuid`, `Duration`, `Ord`/`Ordering`/`PartialOrd`; same `std`/`not(std)` hasher switch |

The `cfg(feature = …)` lines refer to the **test package's** features, so the shim package
must declare `std` and `serde` features with the same names.

## Public import paths the tests use

From the crate under test:

- `priority_queue::PriorityQueue`
- `priority_queue::DoublePriorityQueue`
- (both files import the other queue type in one place, for `From` conversions)

From other crates (must resolve in the shim package):

- `equivalent::Equivalent` — the tests import this trait from crate `equivalent`, so heapdex's
  lookup bound must be **`equivalent::Equivalent`** from crate `equivalent` 1.x, not a
  look-alike trait. The target lists `equivalent ^1.0.1` as a normal dependency, so the
  shim needs `equivalent = "1"` as a (dev-)dependency.
- `serde_test::{assert_tokens, Token}` — pins the exact token stream (file 03).
- `serde::{Deserialize, Serialize}` (derive), `serde_json::to_string`,
  `serde_json::from_str`.
- `uuid::Uuid` (features `v4`, `serde`).
- `twox_hash::XxHash64` (`twox-hash` 1.5, `default-features = false`), only without `std`.
- std/core: `std::collections::hash_map::RandomState`, `std::iter::FromIterator`,
  `std::cmp::Reverse`, `std::hash::{Hash, Hasher}`, `std::time::*`, `core::hash::BuildHasherDefault`,
  `core::cmp::{Ord, Ordering, PartialOrd}`, `core::default::Default`, `core::time::Duration`,
  `std::default::Default`, `std::time::Duration`.

`hashbrown` (a dev-dependency) is not imported by either test file (import scan); it is
presumably for the bench file.

## How upstream runs them (from `.github/workflows/*.yml` at the tag)

- `test.yml`: for each toolchain in {stable, beta, nightly} and each feature set in
  {`""`, `std`, `serde`, `std,serde`}:
  `cargo test --verbose --no-default-features --features "<set>"` and the same with
  `--release`. With the empty set or `serde` alone, the `pqueue_tests`/`doublepq_tests`
  modules compile out; with `serde` alone the serde modules run with the XxHash64 hasher.
- `build.yml`: `cargo build --no-default-features --features "<set>"` over the same
  matrix; `cargo build -v -p test-nostd --target=thumbv6m-none-eabi` (a real no_std
  target); docs.rs check `RUSTDOCFLAGS="--cfg docsrs" cargo +nightly rustdoc --all-features`.
- `static-checks.yml`: `cargo fmt --all -- --check`, `cargo clippy --all-features` (beta),
  `cargo miri test` (nightly, default features), `cargo msrv verify --all-features`.

## Shim recipe for heapdex CI (suggestion)

A package whose **library crate name is `priority_queue`** (e.g. package
`priority-queue-shim`, `[lib] name = "priority_queue"`) containing only
`pub use heapdex::*;`-style re-exports that reproduce the module paths in `00-overview.md`
(at minimum the two root re-exports the tests use), features `default = ["std"]`,
`std = ["heapdex/std"]`, `serde = ["heapdex/serde"]`, and dev-dependencies
`serde_test = "1"`, `serde = { version = "1", features = ["derive"] }`, `serde_json = "1"`,
`uuid = { version = "1", features = ["v4", "serde"] }`,
`twox-hash = { version = "1.5", default-features = false }`, `equivalent = "1"`. Drop the two
fetched files into its `tests/` and run the same four feature sets, debug and release, plus
`cargo miri test`. Also build the no_std check for `thumbv6m-none-eabi` with
`default-features = false`.

The 2.7.0 suite predates the fixes for issues #80/#81, so it should not exercise DPQ
`IterMut::next_back`/`len` in the broken way; whether it touches them at all I did not
check (that would mean reading test bodies).
