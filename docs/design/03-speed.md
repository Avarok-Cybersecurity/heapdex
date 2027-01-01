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

0.1.1 used hashbrown, with its `unsafe` and its SIMD; the table in `src/index/` has neither. The Bench workflow ran both in
one binary on GitHub's runners ([run 53077071213](https://github.com/Avarok-Cybersecurity/heapdex/actions/runs/53077071213)),
36 cells of queue, workload and size. Above 1×, this table is faster:

| Runner | Geometric mean | Lowest cell | Highest cell |
|---|---:|---|---|
| Linux x86-64, AMD EPYC 9V74 | 1.01× | 0.85×, `push` at 100k | 1.15×, `push_pop_mix` at 100k |
| Linux arm64 | 1.02× | 0.85×, `change_priority` at 100k | 1.30×, `push` at 1M |
| macOS arm64 | 1.06× | 0.81×, `push` at 100k | 1.38×, `push` at 1M |

The low cells are at 100,000 because this table doubles at 98,304 entries and hashbrown at 114,688: just after doubling, a
push has paid for a copy the other has not, and a lookup reads a larger table. At 90,000 and 120,000 entries, `push` and
`change_priority` were 1.03–1.28× on an Apple M3 Max (median of 3, loaded machine). Filling the groups further moved the
step past 100,000 but made `push_pop_mix` there 0.78×, so it was dropped.

## Prediction

pop-all and push/pop mix at 100k–1M: 2–4× priority-queue 2.7.0. `change_priority` and
`remove`: 1.3–2× (the hash probe is shared work). `push` into an empty queue: near parity
(dominated by the hash insert, which both pay with the same default SipHash `RandomState`).
`DoublePriorityQueue` (min-max heap, binary): 1.5–2.5× on pops.

## What is not attempted

No change of default hasher (it would change the type `PriorityQueue<I, P>` and break the
drop-in claim), no `unsafe` hole-sifting (measured gains would have to justify it; the swap
form keeps the panic-safety argument of 02-architecture.md simple).
