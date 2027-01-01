# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1] - 2027-01-01

### Fixed

- A project that uses heapdex alone now has only heapdex in its `Cargo.lock`. With 0.2.0 the file also listed serde and six
  packages it needs. Nothing was ever built from them. The feature `std` no longer turns on `std` in serde; that matters
  only if you use the feature `serde` and nothing else in your project turns it on.

## [0.2.0] - 2027-01-01

### Changed

- heapdex brings no other package (0.1.1: 4, priority-queue 2.7.0: 3). The hash table is its own: seven tags compared at
  once in one word, a counter in place of tombstones, no `unsafe`.
- Lookups by another type (`get`, `remove`, `change_priority`, ...) are bounded by `heapdex::Equivalent`, a trait of heapdex
  with the shape of the one in the crate `equivalent`. Borrowed forms (`"text"` for a `String`) work as before. **If your code
  implements or names `equivalent::Equivalent`, add the feature `equivalent`**, which makes the two the same trait:
  `priority-queue = { package = "heapdex", version = "=0.2.0", features = ["equivalent"] }`.
- On average faster than 0.1.1 and 13–15% smaller in memory. In a few combinations of operation, size and machine it is
  slower, down to 0.83×: [docs/design/03-speed.md](docs/design/03-speed.md#our-own-hash-table-against-hashbrown).
- A queue holds at most 1,879,048,192 items. `reserve` beyond that reports the capacity overflow it always reported.

### Removed

- `impl From<indexmap::TryReserveError> for TryReserveError`. **If you convert such an error, wrap it in an error type of
  your own.** heapdex never returned one that needed it.

### Documentation

- Every shown install line pins the exact version, and [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) counts the
  dependencies on all levels beside those of priority-queue. CI checks the pins.

## [0.1.1] - 2026-12-31

### Fixed

- The minimum hashbrown version is 0.16.1. heapdex calls functions hashbrown added in 0.16.1, so with
  0.16.0 in a lock file 0.1.0 did not compile.

## [0.1.0] - 2026-12-23

### Added

- `PriorityQueue` (a 4-ary max-heap) and `DoublePriorityQueue` (a min-max heap), each over a
  dense position index into a hash table, with the public API of priority-queue 2.7.0: the
  same module paths, names, signatures, trait impls, features (`std`, `serde`, `benchmarks`)
  and MSRV (1.65).
- Differential tests against priority-queue 2.7.0, panic-safety tests, and priority-queue's
  own test suite run unmodified in CI.

### Differences from priority-queue 2.7.0

- Every iterator reports an exact `size_hint`; the double queue's `IterMut` iterates from the
  back and reports its length correctly.
- Deserializing a repeated item keeps the last pair instead of panicking.
- After a caught panic in user code the queue stays consistent.
- `IterMut` and `ExtractIf` have no `Drop` impl: the heap order is restored by the next
  operation that needs it, so writes through references that outlive `iter_mut` are honoured.
- See [docs/COMPAT.md](docs/COMPAT.md) for every row.

[Unreleased]: https://github.com/Avarok-Cybersecurity/heapdex/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/Avarok-Cybersecurity/heapdex/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/Avarok-Cybersecurity/heapdex/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/Avarok-Cybersecurity/heapdex/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Avarok-Cybersecurity/heapdex/releases/tag/v0.1.0
