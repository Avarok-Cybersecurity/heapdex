# 03 Speed

## Where the time goes in an indexed heap

The spec's black-box probe (`../spec/performance-claims.md`, Apple M3 Max) shows
priority-queue 2.7.0 spending 584 ns per `pop` at one million elements, against 91 ns for
`std::collections::BinaryHeap`, and 310–330 ns per operation on a push/pop mix. A pop is a
sift-down of about log2(n) levels; at 1M elements every level is a likely cache miss. An
indexed heap adds work per level: it must find each compared priority, and it must update
the position index of every node it moves.

## Mechanism

1. **Priorities inside the heap nodes.** A comparison reads `nodes[c].priority` directly; no
   indirection through the item storage. The children of a node are adjacent.
2. **4-ary layout.** log4(n) levels instead of log2(n): 10 instead of 20 at 1M. Each level
   costs three comparisons in one or two cache lines, and one `pos` write. The `pos` writes
   (random access) halve with the level count.
3. **A dense position index.** `pos` is a `Vec<usize>` indexed by slot: 8 bytes per
   element, far smaller than the item storage, so its random writes stay in cache longer.
4. **No hashing or probing after insert.** Each slot stores its item's hash and table bucket
   index, so a pop erases its table entry and repoints the moved slot's entry directly:
   no probe, no call to the user's `Hash` or `Eq`. Measured on the pop-all workload at 1M:
   removing the two probes took heapdex from about 160 to about 125 ns per pop. Only `push`,
   `change_priority`, `remove`, `get*` and `contains` hash their argument, once.
5. **Bulk paths are O(n).** `From<Vec>`, `FromIterator`, `extend` into a smaller queue and
   the repair after `iter_mut`/`extract_if`/`retain` build the heap bottom-up instead of n
   sifts.

## Choices measured (load 3–5, n = 100k and 1M, ns per op, median of 3)

| Variant | pop_all 1M | push_pop_mix 1M | change_priority 1M |
|---|---|---|---|
| binary heap | 157 | 113 | 208 |
| **4-ary heap (chosen)** | **123** | **98–107** | **156–170** |
| 8-ary heap | 144 | 106–114 | 129–156 |
| 4-ary + Floyd bottom-up pop | 116–130 | 96–103 | — |

The 8-ary layout wins on `change_priority` but loses on pops; Floyd's variant was within
noise and was dropped to keep one sift-down.

The min-max heap's trickle-down first compared all six children and grandchildren. When
all four grandchildren exist, each child has a child that beats it, so only the
grandchildren can be the most extreme descendant: three comparisons instead of five. That
took the double queue's `pop_all` at n = 1,000 from about 69 to about 42 ns per pop.

## Our own hash table against hashbrown

0.1.1 used hashbrown, with its `unsafe` and its SIMD; the table in `src/index/` has neither. Each cell below runs both
releases in turn in one process, at 19 sizes from 1,000 to 1,000,000 around the points where a table doubles, for the twelve
combinations of queue and workload, in 5 processes (`node bench/sweep.mjs`), in two runs on different machines:
[first](https://github.com/Avarok-Cybersecurity/heapdex/actions/runs/53086738189) and
[second](https://github.com/Avarok-Cybersecurity/heapdex/actions/runs/53091384450). Above 1×, this table is faster. The control is 0.1.1 against itself: its spread is the noise.

| Runner | Geometric mean | Lowest cell | Cells below 0.95× | Control: spread, cells below 0.95× |
|---|---:|---|---:|---|
| First: Linux x86-64, Intel Xeon 8573C | 1.16× | 0.88×, `PriorityQueue` `change_priority` at 1,000 | 1 of 228 | 0.97–1.03×, 0 |
| First: Linux arm64 | 1.07× | 0.89×, `DoublePriorityQueue` `push_pop_mix` at 58,000 | 9 of 228 | 0.99–1.01×, 0 |
| First: macOS arm64, Apple M1 | 1.15× | 0.94×, `DoublePriorityQueue` `push` at 1,000,000 | 2 of 228 | 0.89–1.15×, 21 |
| Second: Linux x86-64, AMD EPYC 9V45 | 1.10× | 0.83×, `PriorityQueue` `push_pop_mix` at 130,000 | 9 of 228 | 0.93–1.07×, 3 |
| Second: Linux arm64 | 1.07× | 0.87×, `PriorityQueue` `push_pop_mix` at 1,000,000 | 13 of 228 | 0.96–1.04×, 0 |
| Second: macOS arm64, Apple M1 | 1.15× | 0.83×, `PriorityQueue` `change_priority` at 225,000 | 7 of 228 | 0.91–1.13×, 15 |

The goal was no cell below 0.95×. It is met on average and not in every cell. Two patterns are in both runs:

- `PriorityQueue::change_priority` at 1,000 elements on x86-64: 0.88× and 0.84×, 2 to 3 ns more per call.
- Pushing and popping in turn on arm64 with 58,000 to 70,000 elements, just after both tables have doubled: 0.88–0.93×.

The rest changed between runs. Pushing and popping in turn at 500,000 and 1,000,000 on arm64 was at 0.97–1.04× in the first and
0.87–0.91× in the second, with a quiet control both times, so it depends on something the control does not show, such as where
memory was placed. [The other measurement](05-bench.md#every-cell-on-every-machine), each release in its own processes, has its
lowest cell at 0.85×. Raw data: `bench/results/2027-01-01-sweep*-github-*.jsonl`.

An earlier state of this table doubled at 98,304 entries where hashbrown doubles at 114,688. Just below that size, at 100,000
entries, `push` and `change_priority` were at 0.78–0.85×: a push had paid for a copy the other had not, and a lookup read a
larger table. Three changes removed that: the table now doubles at the same sizes (7 × 2^k); a lookup fetches tags and slots
together instead of one after the other; and what each slot stores about its hash went from 16 to 8 bytes.

What was tried and left out:

- **Five entries per group instead of four.** A smaller table, but more lookups that go on to a second group.
- **Tags and slots of a group in one cache line.** Finding was faster, `pop_all` was 0.82–0.91×.
- **Filling the groups further without moving the doubling point.** `push_pop_mix` at 100,000 was 0.78×.

Memory, counted with an allocator that records every call (`u64` items and priorities, 10 to 1,000,000 elements): 0.85–0.87× of
0.1.1 per element, and 0.81–0.88× at the peak while growing.

## Prediction

pop-all and push/pop mix at 100k–1M: 2–4× priority-queue 2.7.0. `change_priority` and
`remove`: 1.3–2× (the hash probe is shared work). `push` into an empty queue: near parity
(dominated by the hash insert, which both pay with the same default SipHash `RandomState`).
`DoublePriorityQueue` (min-max heap, binary): 1.5–2.5× on pops.

Measured ([Benchmarks](05-bench.md)), that mostly held for the pops on the arm64 and M1 runners (1.44–3.70×), not on x86-64, where
they are 1.07–1.84×. `push` came out faster than predicted.

## What is not attempted

No change of default hasher (it would change the type `PriorityQueue<I, P>` and break the
drop-in claim), no `unsafe` hole-sifting (measured gains would have to justify it; the swap
form keeps the panic-safety argument of 02-architecture.md simple).
