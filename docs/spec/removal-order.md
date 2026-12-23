# Iteration order after append, retain, retain_mut, extract_if (black-box, 2.7.0)

Answers a follow-up question. Probes `src/bin/append_order.rs`, `retain_order.rs` and
`removal_order.rs` in the spec lab; outputs in `notes/append-order.txt`. Notation as in
`edge-cases.md` (`[a1 b2]` = pushes in that order). "iter" = `iter()` order. PQ and DPQ
gave identical iter output in every probe below.

## append(&mut self, other: &mut Self)

| # | self | other | self.iter() afterwards (both queues) |
|---|---|---|---|
| A1 | [] | [x0 y1 z2] | [x0 y1 z2] |
| A2 | [a1 b2 c3] | [d4 e5] | [a1 b2 c3 d4 e5] |
| A3 | [a1] | [b2 c3 d4] | [b2 c3 d4 a1] |
| A4 | [a1 b2 c3] | [c9 d4] | [a1 b2 c3 d4] |
| A5 | [a1 b2] | [b9 c3 d4 e5] | [b9 c3 d4 e5 a1] |
| A6 | [a1 b2 c3] | [b9 d4 e5] (equal length) | [a1 b2 c3 d4 e5] |
| A7 | [a1 b2] | [c3 d4] (equal length) | [a1 b2 c3 d4] |
| A8 | [a1 b2] | [c3 a9 d4] | [c3 a9 d4 b2] |
| A9 | [a1 b2] | [] | [a1 b2] |

`other.len()` is 0 afterwards in every case. Heap order is valid afterwards: pops/sorted
output follow priorities (e.g. A5 sorted: b9 e5 d4 c3 a1; A8 DPQ ascending: b2 c3 d4 a9).

**Rule.** Call the longer queue the base: `other` if `other.len() > self.len()`, otherwise
`self` (ties go to `self`). The result keeps the base's elements, in the base's iteration
order, with the base's item values and priorities. Then come the elements of the other
queue whose items the base does not hold, in that queue's iteration order. Shared items
take the base's copy and slot; the non-base copy is dropped (A4: c stays 3; A5: b becomes
9, in other's first slot; A8: a takes other's value 9 and other's second slot).

## retain / retain_mut: survivors keep their relative order

| # | Queue | Call | iter() afterwards |
|---|---|---|---|
| R1 | [20:1 5:2 1:3] (u32 items) | retain(item is odd) | [5:2 1:3] |
| R2 | [a1 b2 c3 d4 e5 f6] | retain(priority odd) | [a1 c3 e5] |
| R3 | [a1 b2 c3 d4 e5 f6] | retain_mut(priority odd) | [a1 c3 e5] |
| R4 | [a1 b2 c3 d4 e5 f6] | retain(item ≠ a) | [b2 c3 d4 e5 f6] |
| R5 | [a1 b2 c3 d4 e5] | retain(priority odd), predicate call order | calls a, b, c, d, e; result [a1 c3 e5] |

Same for PQ and DPQ. retain and retain_mut call the predicate once per element in
iteration order and compact the survivors without reordering them, like `Vec::retain`.
They do **not** move the last element into a hole. (This corrects
`01-pq-construct-and-query.md`, which listed retain among the swap-style removals; fixed.)

## extract_if: swap-style holes, and the moved element is tested next

| # | Queue | Use | Predicate calls | Yielded | iter() afterwards |
|---|---|---|---|---|---|
| X1 | [a1 b2 c3 d4 e5] | even, collect all | a, b, e, c, d | [b2 d4] | [a1 e5 c3] |
| X2 | [a1 b2 c3 d4 e5 f6] | even, collect all | a, b, f, e, c, d | [b2 f6 d4] | [a1 e5 c3] |
| X3 | [a1 b2 c3 d4 e5 f6] | even, first `next()` then drop | a, b | b2 | [a1 f6 c3 d4 e5] |

Same for PQ and DPQ. extract_if walks the slots in iteration order. When it removes the
element in slot k, the element that was last moves into slot k (as with `remove`) and is
tested **next**, before the walk moves on. In X2: b is removed, f moves into slot 1 and is
tested, f is removed, e moves into slot 1 and is tested and kept, then c and d. Dropping
early (X3) leaves exactly that swapped arrangement, with the unvisited elements untested.

## Summary

| Operation | Survivors' relative order |
|---|---|
| `remove`, `pop`, `pop_if` (accepted), `pop_min`/`pop_max` | swap: last element fills the hole |
| `retain`, `retain_mut` | preserved (`Vec::retain`-like) |
| `extract_if` (full or partial) | swap: last fills the hole and is tested next |
| `append` | longer queue's order first, then the shorter queue's new items (see rule) |
