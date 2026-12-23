# Performance claims and a black-box timing probe

## Complexity claims in the 2.7.0 docs (paraphrased)

| Operation | Claim |
|---|---|
| crate level | changing an element's priority: O(log N) worst case |
| `peek`, `peek_mut` (PQ); `peek_min`, `peek_max`, `peek_min_mut`, `peek_max_mut` (DPQ) | O(1) |
| `push`, `push_increase`, `push_decrease` (both) | O(log N) |
| `change_priority` (both) | lookup O(1) via the hash table, update O(log N) |
| `change_priority_by` (both) | O(log N) worst case |
| `remove` (both) | O(log N) worst case |
| `reserve_exact`, `try_reserve`, `try_reserve_exact` (both) | O(n) |
| `into_sorted_vec` (PQ), `into_ascending_sorted_vec` / `into_descending_sorted_vec` (DPQ) | described as a heap sort (so O(n log n)) |
| `pop`, `pop_min`, `pop_max`, `pop_if`, `extend`, `from`, `iter_mut` drop, `retain`, `append` | no claim stated |

The hash-table O(1) is average-case; the README warns that a non-DoS-resistant hasher
(FxHash) can degrade map operations on adversarial input. README also recommends a custom
`BuildHasher` (example: `hashbrown`'s `DefaultHashBuilder`) for speed.

## Published benchmarks (README at tag 2.7.0)

Run by the author on a Ryzen 9 3900X with nightly `#[bench]` (`cargo bench` on
`benches/priority_queue.rs`). ns/iter, as published:

| Bench | ns/iter |
|---|---|
| priority_change_on_large_queue / _fx / _std | 15 / 11 / 190,345 |
| priority_change_on_small_queue / _fx / _std | 15 / 10 / 1,694 |
| priority_change_on_large_double_queue / _fx | 25 / 21 |
| priority_change_on_small_double_queue / _fx | 26 / 20 |
| push_and_pop / _fx / _std | 31 / 26 / 4 |
| push_and_pop_double / _fx | 31 / 24 |
| push_and_pop_on_large_queue / _fx / _std | 84 / 78 / 71 |
| push_and_pop_on_large_double_queue / _fx | 107 / 106 |
| push_and_pop_min_on_large_double_queue / _fx | 101 / 98 |

(`_std` = `std::collections::BinaryHeap`; its priority change is emulated by rebuilding the
heap, hence the huge numbers. `_fx` = an Fx-style hasher.) The README's own reading: this
crate is a little slower than `BinaryHeap` for push/pop, far faster for priority changes,
and the double queue costs more than the single one on every operation. Queue sizes for
"small"/"large" are not stated in the README.

## My timing probe

Machine: Apple M3 Max (16 cores), 64 GB, macOS 27.2, rustc 1.100.1 (LLVM 23.1.5),
`aarch64-apple-darwin`. Load averages before the runs: 6.12 / 10.89 / 8.24 at session
start, 3.56 / 5.71 / 6.65 just before run 1, 3.71–4.40 during runs (other agents were using
the machine; numbers are indicative, not publication grade).

Build: `cargo build --release` (default release profile, `debug = false`, no LTO, no
`target-cpu`). Program: `src/bin/probe_perf.rs` in the spec lab. Items `u64` 0..n, priorities
`u64` from `StdRng::seed_from_u64(42)`, default `RandomState` hasher for all keyed queues.
Each cell is the **median ns per operation** over 501 reps (n=1k), 21 reps (100k), 5 reps
(1M); two full runs, shown as `run1 / run2`.

Workloads (setup untimed, a fresh full queue per rep where needed):

- `push`: n pushes into a `new()` queue (no pre-reservation).
- `pop_all`: pop until empty from a full queue (`pop_max_all`/`pop_min_all` for DPQ).
- `change_priority`: n `change_priority(random existing key, random priority)` on a full
  queue (keyed_priority_queue: `set_priority`).
- `push_pop_mix`: n × (push a new key, then pop) on a full queue; ns per single op
  (2n ops).
- `remove_random`: remove every key once, in random order.

| workload | impl | n=1k | n=100k | n=1M |
|---|---|---|---|---|
| push | priority-queue | 30.4 / 30.5 | 32.1 / 30.5 | 49.3 / 51.8 |
| push | priority-queue/double | 32.7 / 32.8 | 33.0 / 33.7 | 52.8 / 52.3 |
| push | keyed_priority_queue | 30.2 / 30.7 | 30.0 / 33.7 | 50.1 / 48.1 |
| push | std BinaryHeap | 2.9 / 2.8 | 8.0 / 8.9 | 11.5 / 11.0 |
| pop_all | priority-queue | 41.9 / 41.4 | 138.5 / 155.1 | 584.2 / 593.7 |
| pop_all | keyed_priority_queue | 29.7 / 29.8 | 75.4 / 77.8 | 243.4 / 244.3 |
| pop_all | std BinaryHeap | 14.5 / 15.0 | 54.0 / 55.1 | 91.1 / 87.1 |
| pop_max_all | priority-queue/double | 45.8 / 45.0 | 128.8 / 143.6 | 335.4 / 342.2 |
| pop_min_all | priority-queue/double | 48.8 / 49.0 | 138.9 / 148.2 | 423.6 / 508.5 |
| change_priority | priority-queue | 14.2 / 15.0 | 71.5 / 76.2 | 298.7 / 209.1 |
| change_priority | priority-queue/double | 20.5 / 20.6 | 65.5 / 71.5 | 234.2 / 178.4 |
| change_priority | keyed_priority_queue | 13.7 / 13.6 | 58.5 / 62.0 | 195.9 / 172.8 |
| push_pop_mix | priority-queue | 34.9 / 34.8 | 95.3 / 108.6 | 327.9 / 309.1 |
| push_pop_mix | priority-queue/double | 39.4 / 39.4 | 89.5 / 98.5 | 254.5 / 240.0 |
| push_pop_mix | keyed_priority_queue | 27.5 / 27.9 | 64.4 / 62.5 | 117.3 / 110.0 |
| push_pop_mix | std BinaryHeap | 12.5 / 12.5 | 42.6 / 42.0 | 81.3 / 63.7 |
| remove_random | priority-queue | 27.7 / 27.5 | 71.5 / 68.5 | 211.1 / 162.5 |
| remove_random | priority-queue/double | 32.1 / 30.6 | 76.8 / 71.4 | 164.2 / 151.9 |
| remove_random | keyed_priority_queue | 31.3 / 31.6 | 67.8 / 64.6 | 161.3 / 134.3 |

`priority-queue/double` = `DoublePriorityQueue`; `std BinaryHeap` holds `(priority, item)`
tuples and has no keyed operations.

Observations:

- `push` is dominated by hashing/insertion into the map: ~30 ns at 1k–100k, ~50 ns at 1M,
  roughly equal across the three keyed queues; `BinaryHeap` is 4–10× cheaper.
- `pop_all` is where priority-queue 2.7.0 is weakest: 2.4× keyed_priority_queue and 6.5×
  `BinaryHeap` at 1M. DPQ `pop_max` is *faster* than PQ `pop` at 1M (335 vs 584 ns).
- `push_pop_mix` at 1M: priority-queue 310–330 ns vs keyed_priority_queue ~115 ns vs
  `BinaryHeap` 64–81 ns.
- `change_priority` and `remove_random` are within ~1.3× of keyed_priority_queue.
- Cache effects dominate from 100k up (all costs grow 3–10× from 1k to 1M).

Headroom for heapdex (from this probe, before any heapdex code exists): the gap between
priority-queue and `BinaryHeap` on `pop_all` and `push_pop_mix` at 100k–1M (2.5–6.5×), and
the gap between keyed queues and `BinaryHeap` on `push` (4–10×, the hash insert).

Reproduce: `cd ~/avarok/heapdex-speclab && CARGO_BUILD_JOBS=4 cargo build --release --bin
probe_perf && ./target/release/probe_perf [n ...]` (CSV on stdout).
