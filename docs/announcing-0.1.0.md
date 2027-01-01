# Announcing heapdex 0.1.0: a drop-in replacement for priority-queue with 3.38× faster pops

heapdex 0.1.0 is a drop-in replacement for the Rust priority-queue crate 2.7 whose `pop` is 3.38× faster than priority-queue 2.7.0 at one million elements (141 ns against 477 ns, `u64` items, Apple M3 Max).

By [Thomas Braun](https://thomaspbraun.com), founder of Avarok Cybersecurity and creator of the Citadel Protocol. Published 2026-12-23.

heapdex provides indexed priority queues for Rust: `PriorityQueue` and `DoublePriorityQueue`, with
change-priority and remove-by-item in O(log n), under the same module paths, type names and method
signatures as [priority-queue](https://crates.io/crates/priority-queue) 2.7. priority-queue's own 99
tests pass unmodified against it. Add it with `heapdex = "0.1"`
([crates.io](https://crates.io/crates/heapdex), [docs.rs](https://docs.rs/heapdex)); it needs Rust
1.65 or newer, supports `no_std`, contains no `unsafe` code and is licensed MIT OR Apache-2.0.

## What is heapdex?

heapdex is an indexed priority queue: besides push and pop, it finds an element by its item, so you
can change that item's priority or remove it in O(log n). `PriorityQueue` pops the greatest priority;
`DoublePriorityQueue` pops either end. Indexed queues sit in the inner loop of Dijkstra, A*, event
schedulers and caches with expiry, where pop and change-priority dominate the cost.

heapdex is an independent implementation of priority-queue 2.7's public interface. It owes that
interface and its test suite to priority-queue and its authors.

```rust
use heapdex::PriorityQueue;

let mut tasks = PriorityQueue::new();
tasks.push("write tests", 3);
tasks.push("fix bug", 9);
tasks.push("lunch", 5);

tasks.change_priority("lunch", 10); // O(log n), by item
tasks.remove("write tests");        // O(log n), by item
assert_eq!(tasks.peek(), Some((&"lunch", &10)));
```

## How do I switch from priority-queue to heapdex?

Change one line in Cargo.toml. No `use` line or call site has to change:

```diff
 [dependencies]
- priority-queue = "2.7"
+ priority-queue = { package = "heapdex", version = "=0.1.0" }
```

`use priority_queue::PriorityQueue;` keeps working. Every public item of priority-queue 2.7.0 maps
to a row in [the compatibility notes](https://heapdex.avarok.net/docs/compat/). The differences a
caller can notice are small: exact iterator `size_hint`s, a different arbitrary order among equal
priorities and in `Debug` output, and a queue that stays consistent when your `Ord`, `Hash` or
closure panics.

## How much faster is heapdex than priority-queue?

For pops, 3.38× at one million elements and 2.07× at 100,000. A push-then-pop mix is 3.02× faster at
one million, change-priority 1.60× faster, and the double queue pops 2.40× faster at its greatest end
and 2.25× at its least. Pushing is not faster (see the limits below).

| workload, n = 1,000,000 | heapdex 0.1.0 | priority-queue 2.7.0 | priority-queue ÷ heapdex |
|---|---:|---:|---:|
| `PriorityQueue` pop_all | 141 ns | 477 ns | 3.38× |
| `PriorityQueue` push_pop_mix | 105 ns | 318 ns | 3.02× |
| `PriorityQueue` change_priority | 195 ns | 312 ns | 1.60× |
| `PriorityQueue` remove_random | 203 ns | 219 ns | 1.08× |
| `PriorityQueue` push | 57.5 ns | 57.5 ns | 1.00× |
| `DoublePriorityQueue` pop_all (greatest) | 168 ns | 403 ns | 2.40× |
| `DoublePriorityQueue` pop_min_all (least) | 158 ns | 355 ns | 2.25× |
| `DoublePriorityQueue` push | 62.0 ns | 58.1 ns | 0.94× |

Time per operation; a ratio above 1× means heapdex is faster. At smaller sizes the gap narrows:

| `PriorityQueue` pop_all | heapdex 0.1.0 | priority-queue 2.7.0 | priority-queue ÷ heapdex |
|---|---:|---:|---:|
| n = 1,000 | 34.1 ns | 46.2 ns | 1.35× |
| n = 100,000 | 72.0 ns | 149 ns | 2.07× |
| n = 1,000,000 | 141 ns | 477 ns | 3.38× |

The full tables, with every workload at 1,000, 100,000 and 1,000,000 elements and with
[keyed_priority_queue](https://crates.io/crates/keyed_priority_queue) 0.4.2 and std's `BinaryHeap`
for reference, are on [the project site](https://heapdex.avarok.net/#benchmarks).

## Why is it faster?

- **Priorities live inside the heap.** heapdex keeps a flat 4-ary heap of `(priority, slot)` nodes
  (a min-max heap for `DoublePriorityQueue`) plus an array from slot to heap position. A sift touches
  the priorities it compares and nothing else, and a 4-ary heap has half the levels of a binary heap.
- **Removal never probes or rehashes.** Items are stored in insertion order, and each slot records
  its hash and its hash-table bucket. Removing a slot moves the last item into it and repoints one
  bucket, with no probe and no call to your `Hash` or `Eq`.
- **Repair is deferred.** `iter_mut`, `extract_if` and `retain` mark the order broken, and the next
  operation that needs it rebuilds the heap in O(n). That needs no `Drop` impl and no `unsafe`.

The design is written up in [the design notes](https://heapdex.avarok.net/docs/design/).

## How was it measured?

Everything ran on one machine: an Apple M3 Max (16 cores, 64 GB), Darwin 27.2.0 arm64, with rustc
1.100.1. Items and priorities are random `u64`s with the default `RandomState` hasher. The workloads
are `push` (n pushes into a new queue), `pop_all` (pop a full queue empty), `push_pop_mix` (push a
new item, then pop, n times on a full queue), `change_priority` (n random items) and `remove_random`
(every item once, in random order); the double queue adds the same pops at its least end.

Each cell is the median of 5 fresh processes, and each process reports the median of 5 timed runs
after a warm-up. A ratio is priority-queue's time divided by heapdex's. The raw data is one JSON line
per measurement in
[`bench/results/2026-12-23-apple-m3-max.jsonl`](https://github.com/Avarok-Cybersecurity/heapdex/blob/HEAD/bench/results/2026-12-23-apple-m3-max.jsonl),
and `node bench/drive.mjs` reproduces it. The method is in
[the benchmark chapter](https://heapdex.avarok.net/docs/design/05-bench/).

## How do we know it is a drop-in replacement?

priority-queue's own 99 tests run unmodified against heapdex, in CI on every change, in debug and
release builds and for every feature set, and they pass. Differential tests compare heapdex with
priority-queue 2.7.0 directly. The library builds with Rust 1.65, as priority-queue 2.7 does, and
for `no_std` + `alloc` targets (`wasm32-unknown-unknown` and `thumbv7em-none-eabi` in CI). The
features are the same: `std` (default), `serde` and `benchmarks`.

## What do these numbers not prove?

- **Pushing is not faster.** Pushing into a new queue is level with priority-queue for
  `PriorityQueue` (0.98–1.01×) and slower for `DoublePriorityQueue` (0.87× at 1,000, 0.94× at
  1,000,000).
- **keyed_priority_queue is about as fast on pops.** Against keyed_priority_queue 0.4.2, heapdex's
  pop is 0.91× at 1,000 and 1.06× at 1,000,000. The large gains are against priority-queue.
- **Small queues gain less.** At 1,000 elements, pop is 1.35× faster than priority-queue; the gain
  grows with the queue, as the heap stops fitting in cache.
- **One machine, one item type.** Every number comes from one Apple M3 Max with `u64` items and
  priorities. Larger items, a different hasher or another CPU will move them.
- **Equal priorities pop in a different order.** Code that depends on the order of equal
  priorities, or on `Debug` output, can notice the switch.

## Who builds heapdex?

[heapdex](https://heapdex.avarok.net) is an open-source project of
[Avarok Cybersecurity](https://avarok.net), written by Thomas Braun. Avarok's main product is
[Citadel Workspace](https://work.avarok.net), a post-quantum, peer-to-peer collaborative workspace
built on the Citadel Protocol. heapdex owes its interface and its test suite to priority-queue and
its authors.

The source, issues and changelog are on
[GitHub](https://github.com/Avarok-Cybersecurity/heapdex). Release notes and benchmark updates are
posted on [X at @tbraun96](https://x.com/tbraun96).
