# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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

[Unreleased]: https://github.com/Avarok-Cybersecurity/heapdex/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/Avarok-Cybersecurity/heapdex/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Avarok-Cybersecurity/heapdex/releases/tag/v0.1.0
