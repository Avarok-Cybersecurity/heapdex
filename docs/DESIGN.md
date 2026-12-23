# heapdex design

heapdex is an independent implementation of two indexed priority queues, `PriorityQueue` and
`DoublePriorityQueue`, compatible with the public API of the `priority-queue` 2.7.0 crate. It
was written from the clean-room behavioural specification in [spec/](spec/) and from the
published heap literature; nobody who wrote heapdex code read the source of `priority-queue`.

| Chapter | Contents |
|---|---|
| [01 Interface](design/01-interface.md) | the API being matched, the migration line, deliberate differences |
| [02 Architecture](design/02-architecture.md) | storage layout, the two heap disciplines, invariants |
| [03 Speed](design/03-speed.md) | the speed thesis, the mechanism and the predicted numbers |
| [04 Proof](design/04-proof.md) | tests, property models, the upstream suite, negative controls |
| [05 Benchmarks](design/05-bench.md) | workloads, method, honesty rules |
| [COMPAT.md](COMPAT.md) | one row per public item of the target: same or differs |

Laws that apply to every file: no `unsafe` (`#![forbid(unsafe_code)]`), no I/O, no panics
beyond the ones the API documents, files at or under 250 lines, `no_std` + `alloc` with `std`
as a default feature, and a test that fails first for every behaviour.
