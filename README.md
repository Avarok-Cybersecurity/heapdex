<div align="center">

<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/mark-ondark.svg"> <img src="assets/mark.svg"
alt="heapdex" height="72">
</picture>

# heapdex

**A drop-in replacement for priority-queue 2.7: indexed priority queues for Rust.**

`PriorityQueue` and `DoublePriorityQueue` with change-priority and remove-by-item in O(log n), under the same paths,
names and signatures as the priority-queue crate 2.7. priority-queue's own test suite passes unmodified against
heapdex. MIT OR Apache-2.0, no `unsafe`, `no_std`.

[![crates.io](https://img.shields.io/crates/v/heapdex?style=flat-square&color=b15570)](https://crates.io/crates/heapdex)
[![docs.rs](https://img.shields.io/docsrs/heapdex?style=flat-square)](https://docs.rs/heapdex)
[![CI](https://img.shields.io/github/actions/workflow/status/Avarok-Cybersecurity/heapdex/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/Avarok-Cybersecurity/heapdex/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square)](#license)
[![MSRV](https://img.shields.io/badge/MSRV-1.65-6E59A5?style=flat-square)](#compatibility)
[![drop-in](https://img.shields.io/badge/priority--queue%202.7-suite%20passing-b15570?style=flat-square)](docs/COMPAT.md)
[![speed](https://img.shields.io/badge/pop-1.56%C3%97%20faster%20than%20priority--queue-b15570?style=flat-square)](#benchmarks)

[Quick start](#quick-start) · [Migrating from priority-queue](#migrating-from-priority-queue) ·
[Benchmarks](#benchmarks) · [Limits](#what-this-does-not-prove) · [FAQ](#questions-people-ask) · Website:
[heapdex.avarok.net](https://heapdex.avarok.net)

</div>

---

**Status.** Version 0.2.1, [on crates.io](https://crates.io/crates/heapdex).

**What it is.** heapdex is an indexed priority queue for Rust: besides push and pop, it finds an element by its item, so
you can change an item's priority or remove it in O(log n). `PriorityQueue` pops the greatest priority;
`DoublePriorityQueue` pops either end. It is a drop-in replacement for the [priority-queue](https://crates.io/crates/priority-queue)
crate 2.7: the same module paths, type names, method signatures, trait impls, features and minimum Rust version.

**Why it exists.** Indexed queues sit in the inner loop of Dijkstra, A*, event schedulers and caches with expiry, where
pop and change-priority dominate. heapdex keeps each priority inside a flat 4-ary heap (a min-max heap for the double
queue), so a sift touches the priorities it compares and nothing else, and it never rehashes an item after insert.

**How fast.** On a GitHub runner (AMD EPYC 9V45) with one million elements, `pop` is **1.56× faster than priority-queue
2.7.0** (197 ns against 307 ns), a push-then-pop mix 1.46×, change-priority 1.60×, push 1.57× and remove-by-item 1.18×;
on an arm64 and an Apple M1 runner pop is 2.16× and 3.70×. The double queue pops 1.68× (greatest) and 1.84× (least)
faster. At 1,000 elements several operations are level and a push-pop mix is slower, 0.85×. Every number is in the
tables below, [for all three machines](docs/design/05-bench.md#every-cell-on-every-machine) and in the raw JSON lines.

## Quick start

```toml
[dependencies]
heapdex = "=0.2.1"
```

```rust
use heapdex::{DoublePriorityQueue, PriorityQueue};

let mut tasks = PriorityQueue::new();
tasks.push("write tests", 3);
tasks.push("fix bug", 9);
tasks.push("lunch", 5);

tasks.change_priority("lunch", 10); // O(log n), by item
tasks.remove("write tests");        // O(log n), by item
assert_eq!(tasks.peek(), Some((&"lunch", &10)));
assert_eq!(tasks.into_sorted_vec(), ["lunch", "fix bug"]);

let mut deadlines: DoublePriorityQueue<u32, u64> = (1..=5).map(|id| (id, 100 * u64::from(id))).collect();
assert_eq!(deadlines.pop_min(), Some((1, 100)));
assert_eq!(deadlines.pop_max(), Some((5, 500)));
```

This is [`examples/quick_start.rs`](examples/quick_start.rs), which CI runs.

## Migrating from priority-queue

One line in Cargo.toml; no source change:
```diff
 [dependencies]
- priority-queue = "2.7"
+ priority-queue = { package = "heapdex", version = "=0.2.1" }
```

The pin is exact, so no later version reaches you before you choose it. `use priority_queue::PriorityQueue;` keeps working. Every public item of priority-queue 2.7.0 maps to a row in
[docs/COMPAT.md](docs/COMPAT.md); the differences a caller can notice:

| | priority-queue 2.7.0 | heapdex |
|---|---|---|
| iterator `size_hint` | `(0, None)` | exact (`ExtractIf`: `(0, Some(unvisited))`) |
| `DoublePriorityQueue::iter_mut` from the back, `len()` | broken (issues #80, #81) | correct |
| deserializing a repeated item | panics | the last pair wins, as `FromIterator` |
| a panic in your `Ord`/`Hash`/`Eq`/closure, caught | can leave the queue inconsistent (#86) | the queue stays consistent |
| writes through `iter_mut` references kept past the iterator | not re-heapified (#83) | taken into account |
| a type of yours that implements `equivalent::Equivalent` | works in lookups | needs the feature `equivalent`, or an `impl heapdex::Equivalent` (since 0.2.0) |
| `From<indexmap::TryReserveError>` | yes | no (since 0.2.0) |
| order among equal priorities, `Debug` entry order, exact `capacity()` | its own | a different arbitrary order; same guarantees |

## Benchmarks

heapdex against priority-queue 2.7.0 (the crate it replaces), [keyed_priority_queue](https://crates.io/crates/keyed_priority_queue)
0.4.2 (another indexed heap) and std's `BinaryHeap` (no keyed operations; shown for reference). `u64` items and random
`u64` priorities, default `RandomState` hasher. Workloads: `push` (n pushes into a new queue), `pop_all` (pop a full
queue empty), `push_pop_mix` (push a new item, then pop, n times on a full queue), `change_priority` (n random items),
`remove_random` (every item once, in random order); the double queue adds the same pops at its least end. Method:
[docs/design/05-bench.md](docs/design/05-bench.md). Reproduce: `node bench/drive.mjs`.

<!-- bench:start (generated by scripts/bench-charts.mjs; do not edit) -->
Machine: AMD EPYC 9V45 96-Core Processor, 4 cores, 16 GB, Linux 7.0.0-1024-azure x64, rustc 1.101.0 (4fe83d837 2026-12-22). Each cell is the median of 5 fresh processes; each process reports the median of 5 timed runs after a warm-up. A ratio is the other crate's time divided by heapdex's (above 1× means heapdex is faster). Raw data: [`bench/results/2027-01-01-github-linux-x64.jsonl`](bench/results/2027-01-01-github-linux-x64.jsonl).

### PriorityQueue

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-pq-dark.svg">
  <img src="assets/bench-pq.svg" alt="PriorityQueue: ns per operation at n = 1000000, as in the table below" width="100%">
</picture>

| workload | n | heapdex 0.2.0 | priority-queue 2.7.0 | priority-queue ÷ heapdex | keyed_priority_queue 0.4.2 | keyed_priority_queue ÷ heapdex | std BinaryHeap |
|---|---:|---:|---:|---:|---:|---:|---:|
| push | 1,000 | 26.2 ns | 31.5 ns | 1.20× | 33.0 ns | 1.26× | 2.11 ns |
| push | 100,000 | 39.1 ns | 51.1 ns | 1.31× | 53.3 ns | 1.36× | 9.75 ns |
| push | 1,000,000 | 57.9 ns | 90.7 ns | 1.57× | 96.4 ns | 1.66× | 9.72 ns |
| pop_all | 1,000 | 35.3 ns | 34.8 ns | 0.99× | 32.9 ns | 0.93× | 22.6 ns |
| pop_all | 100,000 | 95.0 ns | 133 ns | 1.40× | 98.4 ns | 1.03× | 49.4 ns |
| pop_all | 1,000,000 | 197 ns | 307 ns | 1.56× | 207 ns | 1.05× | 87.9 ns |
| push_pop_mix | 1,000 | 34.5 ns | 29.3 ns | 0.85× | 35.5 ns | 1.03× | 13.7 ns |
| push_pop_mix | 100,000 | 67.0 ns | 83.6 ns | 1.25× | 71.7 ns | 1.07× | 39.8 ns |
| push_pop_mix | 1,000,000 | 160 ns | 233 ns | 1.46× | 136 ns | 0.85× | 61.1 ns |
| change_priority | 1,000 | 17.7 ns | 18.7 ns | 1.05× | 17.9 ns | 1.01× | – |
| change_priority | 100,000 | 41.1 ns | 66.5 ns | 1.62× | 60.7 ns | 1.48× | – |
| change_priority | 1,000,000 | 159 ns | 254 ns | 1.60× | 205 ns | 1.29× | – |
| remove_random | 1,000 | 23.5 ns | 28.2 ns | 1.20× | 26.8 ns | 1.14× | – |
| remove_random | 100,000 | 46.6 ns | 61.1 ns | 1.31× | 64.6 ns | 1.39× | – |
| remove_random | 1,000,000 | 175 ns | 207 ns | 1.18× | 186 ns | 1.06× | – |

### DoublePriorityQueue

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-dpq-dark.svg">
  <img src="assets/bench-dpq.svg" alt="DoublePriorityQueue: ns per operation at n = 1000000, as in the table below" width="100%">
</picture>

| workload | n | heapdex 0.2.0 | priority-queue 2.7.0 | priority-queue ÷ heapdex | std BinaryHeap |
|---|---:|---:|---:|---:|---:|
| push | 1,000 | 32.1 ns | 31.2 ns | 0.97× | 2.07 ns |
| push | 100,000 | 47.7 ns | 50.3 ns | 1.06× | 9.73 ns |
| push | 1,000,000 | 70.2 ns | 92.8 ns | 1.32× | 9.75 ns |
| pop_all | 1,000 | 35.2 ns | 40.7 ns | 1.16× | 22.6 ns |
| pop_all | 100,000 | 121 ns | 129 ns | 1.07× | 49.2 ns |
| pop_all | 1,000,000 | 223 ns | 375 ns | 1.68× | 87.7 ns |
| pop_min_all | 1,000 | 33.8 ns | 41.5 ns | 1.23× | 22.6 ns |
| pop_min_all | 100,000 | 124 ns | 145 ns | 1.16× | 49.2 ns |
| pop_min_all | 1,000,000 | 220 ns | 404 ns | 1.84× | 87.2 ns |
| push_pop_mix | 1,000 | 34.9 ns | 32.7 ns | 0.94× | 13.7 ns |
| push_pop_mix | 100,000 | 77.7 ns | 90.3 ns | 1.16× | 39.7 ns |
| push_pop_mix | 1,000,000 | 176 ns | 297 ns | 1.69× | 61.3 ns |
| push_pop_min_mix | 1,000 | 35.8 ns | 32.3 ns | 0.90× | 13.3 ns |
| push_pop_min_mix | 100,000 | 76.4 ns | 89.5 ns | 1.17× | 40.0 ns |
| push_pop_min_mix | 1,000,000 | 176 ns | 288 ns | 1.63× | 61.8 ns |
| change_priority | 1,000 | 26.1 ns | 28.6 ns | 1.10× | – |
| change_priority | 100,000 | 63.9 ns | 75.2 ns | 1.18× | – |
| change_priority | 1,000,000 | 232 ns | 281 ns | 1.21× | – |
| remove_random | 1,000 | 32.5 ns | 32.2 ns | 0.99× | – |
| remove_random | 100,000 | 68.2 ns | 72.7 ns | 1.07× | – |
| remove_random | 1,000,000 | 220 ns | 232 ns | 1.06× | – |

<!-- bench:end -->

### How it compares

| | heapdex 0.2.0 | priority-queue 2.7.0 | keyed_priority_queue 0.4.2 | std `BinaryHeap` |
|---|---|---|---|---|
| change priority / remove by item | yes | yes | yes | no |
| double-ended (min and max) | `DoublePriorityQueue` | `DoublePriorityQueue` | no | no |
| `serde` | yes | yes | no | yes (in serde) |
| `no_std` + `alloc` | yes | yes | not stated | yes (`alloc`) |
| [dependencies](docs/DEPENDENCIES.md), all levels | 0 (0.1.1: 4) | 3 | 3 | 0 |
| `unsafe` in the crate | none (`forbid`) | not stated | not stated | – |
| licence | MIT OR Apache-2.0 | LGPL-3.0-or-later OR MPL-2.0 | MIT | MIT OR Apache-2.0 |

## What this does not prove

- **Small queues gain little, and some lose.** At 1,000 elements pop is level (0.99×), a push-pop mix is slower (0.85×;
  0.90–0.94× for `DoublePriorityQueue`), and so is `DoublePriorityQueue::push` (0.97×). The gains grow with the queue.
- **keyed_priority_queue is as fast on pops.** Against keyed_priority_queue 0.4.2, pop is 0.93–1.05× and the push-pop
  mix 0.85× at 1,000,000 (slower); change-priority is up to 1.48× and push 1.26–1.66× faster.
- **Removal by item is close** for `DoublePriorityQueue`: 0.99–1.07×.
- **0.2.0 is not faster than 0.1.1 everywhere.** Its own hash table is faster on average, and slower in a few
  combinations of operation, size and machine: [down to 0.83×](docs/design/03-speed.md#our-own-hash-table-against-hashbrown).
- **Shared machines, one item type.** The numbers come from virtual machines on GitHub with `u64` items and priorities.
  Larger items, a different hasher or another CPU will move them: the three machines differ by more than 2× on pop.
- **Compatibility** rests on priority-queue's own 99 tests, the 230-row COMPAT table and differential tests against
  priority-queue 2.7.0; code that depends on the order of equal priorities or on `Debug` output can notice the change.

## Compatibility

- Rust 1.65 or newer for the library, as priority-queue 2.7; the test suite needs a current stable.
- `no_std` + `alloc` with `default-features = false` (then pass a hasher, as with priority-queue). Builds for
  `wasm32-unknown-unknown` and `thumbv7em-none-eabi` in CI.
- Features: `std` (default), `serde`, `equivalent`, `benchmarks` (accepted; no effect).
- Item by item: [docs/COMPAT.md](docs/COMPAT.md).

## How it works

- **Store**: items in insertion order (`Vec`), each with its hash and its bucket in a hash table of
  heapdex's own, from hash to slot. Removing a slot moves the last item into it, repointing one bucket with no probe and no
  call to your `Hash` or `Eq`.
- **Heap**: a `Vec` of `(priority, slot)` nodes plus a `Vec` from slot to node index. `PriorityQueue` keeps a 4-ary
  max-heap (half the levels of a binary heap); `DoublePriorityQueue` keeps a min-max heap whose trickle-down compares
  only grandchildren when all four exist.
- **Deferred repair**: `iter_mut`, `extract_if` and `retain` mark the order broken and the next operation that needs
  it rebuilds the heap in O(n), so no `Drop` impl and no `unsafe` are needed.

Design notes: [docs/DESIGN.md](docs/DESIGN.md).

## Questions people ask

**Is heapdex a drop-in replacement for priority-queue?** Yes for code using priority-queue 2.7's public API: rename the
dependency (above). priority-queue's own 99 integration tests pass unchanged against heapdex, in CI on every change,
in debug and release and for every feature set. The differences are listed above and in COMPAT.

**Is heapdex faster than priority-queue?** For large queues, yes: pops are 1.56× faster at one million elements and 1.40×
at 100,000, change-priority 1.60–1.62×. At 1,000 elements they are level, and a push-pop mix is slower (0.85×). See [Benchmarks](#benchmarks).

**Can I use it in a commercial or closed-source project?** Yes: heapdex is licensed MIT OR Apache-2.0 at your option and brings no other package.

**How do I migrate from priority-queue?** Change `priority-queue = "2.7"` to
`priority-queue = { package = "heapdex", version = "=0.2.1" }` in Cargo.toml; no `use` line or call site has to change.

**Should I use std's `BinaryHeap` instead?** If you never change a priority or remove by item, yes: it is 1.6–16×
faster because it keeps no index. heapdex is for when you need to find an element again.

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md) (clean-room rules apply) and [SECURITY.md](SECURITY.md) for private reports.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in heapdex by you, as
defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions. See
[NOTICE](NOTICE) for how it was written.

---
<!-- more-software:begin -->Enjoy superior, free, open-source, non-GPL licensed software? Consider following Thomas Braun
([GitHub](https://github.com/tbraun96) ◆ [thomaspbraun.com](https://thomaspbraun.com) ◆ [LinkedIn](https://linkedin.com/in/tpbraun) ◆ [Medium Blog](https://blog.thomaspbraun.com/)).
Here's a list of more software: [leafmark](https://leafmark.avarok.net) (PDF to Markdown) ◆ [scribal](https://scribal.avarok.net) (HTML to Markdown) ◆ [perennial](https://perennial.avarok.net) (persistent collections) ◆ [tinto](https://tinto.avarok.net) (terminal colours) ◆ [heic-rs](https://heic-rs.avarok.net) (HEIC codec) ◆ [glance](https://glance.avarok.net/) (accessibility checker) ◆ [swath](https://swath.avarok.net) (image processing) ◆ [contourist](https://contourist.avarok.net) (bitmap to SVG tracing) ◆ [figtrim](https://figtrim.avarok.net) (short float formatting) ◆ [hueline](https://hueline.avarok.net) (ANSI to HTML) ◆ [spanwise](https://spanwise.avarok.net) (intervals for Python) ◆ [vtgrid](https://vtgrid.avarok.net) (terminal screen for Python) ◆ [geocrumb](https://geocrumb.avarok.net) (geohashes for Python) ◆ [flintstack](https://flintstack.avarok.net) (flame graphs) ◆ [leaptick](https://leaptick.avarok.net) (time scales and epochs) ◆ [atlas](https://atlasinference.io) (LLM inference engine) ◆ [dgx-vllm](https://github.com/Avarok-Cybersecurity/dgx-vllm) (vLLM for DGX) ◆ [Citadel Workspace](https://work.avarok.net) (post-quantum workspace) ◆ [Citadel Protocol SDK](https://avarok.net) (post-quantum encryption SDK) ◆ [vortex](https://vortex.avarok.net) (worker pool) ◆ [zstd-rs](https://zstd-rs.avarok.net) (Zstandard codec) ◆ [rsadb](https://rsadb.avarok.net) (Android Debug Bridge client) ◆ [lattice-db](https://avarok-cybersecurity.github.io/lattice-db/) (graph and vector database) ◆ [rillz](https://github.com/Avarok-Cybersecurity/rillz) (small-frame lossless codec) ◆ [geoharness](https://geo.avarok.net) (site build and deploy) ◆ [ccox](https://github.com/Avarok-Cybersecurity/ccox) (code compliance checks) ◆ [atsgate](https://ats.express) (resume scorer)<!-- more-software:end -->
