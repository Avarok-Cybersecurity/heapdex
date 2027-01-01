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
[![speed](https://img.shields.io/badge/pop-3.38%C3%97%20faster%20than%20priority--queue-b15570?style=flat-square)](#benchmarks)

[Quick start](#quick-start) · [Migrating from priority-queue](#migrating-from-priority-queue) ·
[Benchmarks](#benchmarks) · [Limits](#what-this-does-not-prove) · [FAQ](#questions-people-ask) · Website:
[heapdex.avarok.net](https://heapdex.avarok.net)

</div>

---

**Status.** Version 0.1.1, [on crates.io](https://crates.io/crates/heapdex).

**What it is.** heapdex is an indexed priority queue for Rust: besides push and pop, it finds an element by its item, so
you can change an item's priority or remove it in O(log n). `PriorityQueue` pops the greatest priority;
`DoublePriorityQueue` pops either end. It is a drop-in replacement for the [priority-queue](https://crates.io/crates/priority-queue)
crate 2.7: the same module paths, type names, method signatures, trait impls, features and minimum Rust version.

**Why it exists.** Indexed queues sit in the inner loop of Dijkstra, A*, event schedulers and caches with expiry, where
pop and change-priority dominate. heapdex keeps each priority inside a flat 4-ary heap (a min-max heap for the double
queue), so a sift touches the priorities it compares and nothing else, and it never rehashes an item after insert.

**How fast.** On an Apple M3 Max with one million elements, `pop` is **3.38× faster than priority-queue 2.7.0** (141 ns
against 477 ns) and a push-then-pop mix 3.02× faster; change-priority is 1.60× and remove-by-item 1.08× faster. At
100,000 elements pop is 2.07× faster. The double queue pops 2.40× (greatest) and 2.25× (least) faster at one million.
Pushing into a new queue is level with priority-queue for `PriorityQueue` and 0.87–0.94× (slower) for
`DoublePriorityQueue`. Every number is in the tables below and the raw JSON lines.

## Quick start

```toml
[dependencies]
heapdex = "=0.1.1"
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
+ priority-queue = { package = "heapdex", version = "=0.1.1" }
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
| a type of yours that implements `equivalent::Equivalent` | works in lookups | needs the feature `equivalent`, or an `impl heapdex::Equivalent` (after 0.1.1) |
| `From<indexmap::TryReserveError>` | yes | no (after 0.1.1) |
| order among equal priorities, `Debug` entry order, exact `capacity()` | its own | a different arbitrary order; same guarantees |

## Benchmarks

heapdex against priority-queue 2.7.0 (the crate it replaces), [keyed_priority_queue](https://crates.io/crates/keyed_priority_queue)
0.4.2 (another indexed heap) and std's `BinaryHeap` (no keyed operations; shown for reference). `u64` items and random
`u64` priorities, default `RandomState` hasher. Workloads: `push` (n pushes into a new queue), `pop_all` (pop a full
queue empty), `push_pop_mix` (push a new item, then pop, n times on a full queue), `change_priority` (n random items),
`remove_random` (every item once, in random order); the double queue adds the same pops at its least end. Method:
[docs/design/05-bench.md](docs/design/05-bench.md). Reproduce: `node bench/drive.mjs`.

<!-- bench:start (generated by scripts/bench-charts.mjs; do not edit) -->
Machine: Apple M3 Max, 16 cores, 64 GB, Darwin 27.2.0 arm64, rustc 1.100.1 (20ddd0171 2026-11-25). Each cell is the median of 5 fresh processes; each process reports the median of 5 timed runs after a warm-up. A ratio is the other crate's time divided by heapdex's (above 1× means heapdex is faster). Raw data: [`bench/results/2026-12-23-apple-m3-max.jsonl`](bench/results/2026-12-23-apple-m3-max.jsonl).

### PriorityQueue

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-pq-dark.svg">
  <img src="assets/bench-pq.svg" alt="PriorityQueue: ns per operation at n = 1000000, as in the table below" width="100%">
</picture>

| workload | n | heapdex 0.1.0 | priority-queue 2.7.0 | priority-queue ÷ heapdex | keyed_priority_queue 0.4.2 | keyed_priority_queue ÷ heapdex | std BinaryHeap |
|---|---:|---:|---:|---:|---:|---:|---:|
| push | 1,000 | 41.8 ns | 40.8 ns | 0.98× | 36.4 ns | 0.87× | 3.46 ns |
| push | 100,000 | 36.3 ns | 36.5 ns | 1.01× | 34.7 ns | 0.96× | 8.27 ns |
| push | 1,000,000 | 57.5 ns | 57.5 ns | 1.00× | 53.8 ns | 0.94× | 9.48 ns |
| pop_all | 1,000 | 34.1 ns | 46.2 ns | 1.35× | 31.0 ns | 0.91× | 16.4 ns |
| pop_all | 100,000 | 72.0 ns | 149 ns | 2.07× | 75.1 ns | 1.04× | 53.2 ns |
| pop_all | 1,000,000 | 141 ns | 477 ns | 3.38× | 150 ns | 1.06× | 93.4 ns |
| push_pop_mix | 1,000 | 30.3 ns | 39.8 ns | 1.31× | 28.3 ns | 0.94× | 12.9 ns |
| push_pop_mix | 100,000 | 59.0 ns | 103 ns | 1.74× | 57.8 ns | 0.98× | 42.1 ns |
| push_pop_mix | 1,000,000 | 105 ns | 318 ns | 3.02× | 111 ns | 1.05× | 66.2 ns |
| change_priority | 1,000 | 25.5 ns | 26.9 ns | 1.06× | 27.3 ns | 1.07× | – |
| change_priority | 100,000 | 53.7 ns | 87.5 ns | 1.63× | 73.0 ns | 1.36× | – |
| change_priority | 1,000,000 | 195 ns | 312 ns | 1.60× | 259 ns | 1.33× | – |
| remove_random | 1,000 | 34.5 ns | 41.0 ns | 1.19× | 45.7 ns | 1.33× | – |
| remove_random | 100,000 | 68.1 ns | 73.5 ns | 1.08× | 74.7 ns | 1.10× | – |
| remove_random | 1,000,000 | 203 ns | 219 ns | 1.08× | 177 ns | 0.87× | – |

### DoublePriorityQueue

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-dpq-dark.svg">
  <img src="assets/bench-dpq.svg" alt="DoublePriorityQueue: ns per operation at n = 1000000, as in the table below" width="100%">
</picture>

| workload | n | heapdex 0.1.0 | priority-queue 2.7.0 | priority-queue ÷ heapdex | std BinaryHeap |
|---|---:|---:|---:|---:|---:|
| push | 1,000 | 46.3 ns | 40.5 ns | 0.87× | 3.42 ns |
| push | 100,000 | 40.9 ns | 35.9 ns | 0.88× | 8.10 ns |
| push | 1,000,000 | 62.0 ns | 58.1 ns | 0.94× | 9.30 ns |
| pop_all | 1,000 | 40.7 ns | 60.8 ns | 1.49× | 16.7 ns |
| pop_all | 100,000 | 89.0 ns | 138 ns | 1.55× | 53.0 ns |
| pop_all | 1,000,000 | 168 ns | 403 ns | 2.40× | 93.7 ns |
| pop_min_all | 1,000 | 41.5 ns | 53.8 ns | 1.30× | 16.0 ns |
| pop_min_all | 100,000 | 91.3 ns | 142 ns | 1.55× | 52.6 ns |
| pop_min_all | 1,000,000 | 158 ns | 355 ns | 2.25× | 89.1 ns |
| push_pop_mix | 1,000 | 34.5 ns | 39.5 ns | 1.14× | 13.1 ns |
| push_pop_mix | 100,000 | 71.2 ns | 93.7 ns | 1.32× | 40.3 ns |
| push_pop_mix | 1,000,000 | 147 ns | 279 ns | 1.90× | 70.0 ns |
| push_pop_min_mix | 1,000 | 35.9 ns | 43.9 ns | 1.22× | 12.8 ns |
| push_pop_min_mix | 100,000 | 71.5 ns | 96.6 ns | 1.35× | 40.3 ns |
| push_pop_min_mix | 1,000,000 | 161 ns | 314 ns | 1.95× | 69.4 ns |
| change_priority | 1,000 | 30.4 ns | 33.5 ns | 1.10× | – |
| change_priority | 100,000 | 70.3 ns | 80.3 ns | 1.14× | – |
| change_priority | 1,000,000 | 228 ns | 261 ns | 1.14× | – |
| remove_random | 1,000 | 44.6 ns | 44.8 ns | 1.00× | – |
| remove_random | 100,000 | 77.2 ns | 77.3 ns | 1.00× | – |
| remove_random | 1,000,000 | 184 ns | 243 ns | 1.32× | – |

<!-- bench:end -->

### How it compares

| | heapdex 0.1.0 | priority-queue 2.7.0 | keyed_priority_queue 0.4.2 | std `BinaryHeap` |
|---|---|---|---|---|
| change priority / remove by item | yes | yes | yes | no |
| double-ended (min and max) | `DoublePriorityQueue` | `DoublePriorityQueue` | no | no |
| `serde` | yes | yes | no | yes (in serde) |
| `no_std` + `alloc` | yes | yes | not stated | yes (`alloc`) |
| [dependencies](docs/DEPENDENCIES.md), all levels | 0 (0.1.1: 4) | 3 | 3 | 0 |
| `unsafe` in the crate | none (`forbid`) | not stated | not stated | – |
| licence | MIT OR Apache-2.0 | LGPL-3.0-or-later OR MPL-2.0 | MIT | MIT OR Apache-2.0 |

## What this does not prove

- **Pushing is not faster.** Pushing into a new queue is level with priority-queue for `PriorityQueue` (0.98–1.01×)
  and slower for `DoublePriorityQueue` (0.87× at 1,000, 0.94× at 1,000,000).
- **keyed_priority_queue is as fast on pops.** Against keyed_priority_queue 0.4.2, heapdex's pop is 0.91× at 1,000 and
  1.06× at 1,000,000, the push-pop mix 0.94–1.05×, remove-by-item 0.87× at 1,000,000 (slower); heapdex is 1.33–1.36×
  faster at change-priority from 100,000 up. The big wins are against priority-queue.
- **Small queues gain less.** At 1,000 elements, pop is 1.35× and change-priority 1.06× faster than priority-queue;
  the gains grow with the queue, as the heap stops fitting in cache.
- **Removal by item is close.** `remove` is 1.08× faster for `PriorityQueue` at 100,000 and 1,000,000, and level
  (1.00×) for `DoublePriorityQueue` up to 100,000.
- **One machine, one item type.** Every number comes from one Apple M3 Max with `u64` items and priorities; larger
  items, a different hasher or another CPU will move them.
- **Compatibility** rests on priority-queue's own 99 tests, the 229-row COMPAT table and differential tests against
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

**Is heapdex faster than priority-queue?** For pops, yes: 3.38× at one million elements and 2.07× at 100,000, and
3.02× on a push-pop mix at one million. Change-priority is 1.60–1.63× faster from 100,000 up, removal 1.08×, and push
is level (slower for the double queue). The numbers are in [Benchmarks](#benchmarks).

**Can I use it in a commercial or closed-source project?** Yes: heapdex is licensed MIT OR Apache-2.0 at your option and brings no other package.

**How do I migrate from priority-queue?** Change `priority-queue = "2.7"` to
`priority-queue = { package = "heapdex", version = "=0.1.1" }` in Cargo.toml; no `use` line or call site has to change.

**Should I use std's `BinaryHeap` instead?** If you never change a priority or remove by item, yes: it is 1.4–12×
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
Here's a list of more software: [leafmark](https://leafmark.avarok.net) (PDF to Markdown) ◆ [scribal](https://scribal.avarok.net) (HTML to Markdown) ◆ [perennial](https://perennial.avarok.net) (persistent collections) ◆ [tinto](https://tinto.avarok.net) (terminal colours) ◆ [heic-rs](https://heic-rs.avarok.net) (HEIC codec) ◆ [glance](https://glance.avarok.net/) (accessibility checker) ◆ [swath](https://swath.avarok.net) (image processing) ◆ [contourist](https://contourist.avarok.net) (bitmap to SVG tracing) ◆ [figtrim](https://figtrim.avarok.net) (short float formatting) ◆ [hueline](https://hueline.avarok.net) (ANSI to HTML) ◆ [spanwise](https://spanwise.avarok.net) (intervals for Python) ◆ [vtgrid](https://vtgrid.avarok.net) (terminal screen for Python) ◆ [geocrumb](https://geocrumb.avarok.net) (geohashes for Python) ◆ [flintstack](https://flintstack.avarok.net) (flame graphs) ◆ [atlas](https://atlasinference.io) (LLM inference engine) ◆ [dgx-vllm](https://github.com/Avarok-Cybersecurity/dgx-vllm) (vLLM for DGX) ◆ [Citadel Workspace](https://work.avarok.net) (post-quantum workspace) ◆ [Citadel Protocol SDK](https://avarok.net) (post-quantum encryption SDK) ◆ [vortex](https://vortex.avarok.net) (worker pool) ◆ [zstd-rs](https://zstd-rs.avarok.net) (Zstandard codec) ◆ [rsadb](https://rsadb.avarok.net) (Android Debug Bridge client) ◆ [lattice-db](https://avarok-cybersecurity.github.io/lattice-db/) (graph and vector database) ◆ [rillz](https://github.com/Avarok-Cybersecurity/rillz) (small-frame lossless codec) ◆ [geoharness](https://geo.avarok.net) (site build and deploy) ◆ [ccox](https://github.com/Avarok-Cybersecurity/ccox) (code compliance checks) ◆ [atsgate](https://ats.express) (resume scorer)<!-- more-software:end -->
