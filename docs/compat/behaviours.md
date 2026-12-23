# Crate-level behaviours

Part of the [compatibility table](../COMPAT.md). These rows cover behaviour that spans
several methods: orders, formats, duplicate handling, equality, auto traits, panics and
internal layout. Rows the spec marks **[order]** are undocumented in the target but heapdex
matches them anyway, so `into_vec`, iteration and serialized bytes agree with the target
element for element. Rows marked **[tie]** are unspecified in both crates and are not
matched.

## Orders

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| Iteration order | insertion order of distinct items; a repeated push keeps the first slot | identical | same | `01-pq-construct-and-query.md`, E32, E34, E57 [order] |
| Order after a removal | the element last in iteration order moves into the removed slot (`remove`, `pop`, `pop_if`, `extract_if`); `retain` and `retain_mut` keep the survivors' relative order | identical | same | E35, E36, E123, `removal-order.md` [order] |
| Order after `change_priority` | unchanged | identical | same | E16 [order] |
| Reverse iteration | exact reverse of iteration order | identical | same | E33, E48, E57 |
| Visit order of `retain` / `retain_mut` / `extract_if` | iteration order | identical | same | E38 [order] |
| Order kept by `From` between the two queues | iteration order carried over in both directions | identical | same | E94, E95 |
| Order among equal priorities | arbitrary but repeatable, hasher-independent, not FIFO (e.g. pops `a, e, d, c, b` for five equal pushes) | unspecified; heapdex's own repeatable order from its 4-ary heap (PQ) and min-max heap (DPQ) | differs | affects `peek`, `pop*`, sorted vecs and sorted iterators only when priorities tie. E24 to E31, E80 [tie] |

## Debug format

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| PQ Debug shape | `PriorityQueue { store: {Index(k): (item, priority), …} }`; empty: `PriorityQueue { store: {} }`; `{:#?}` is the standard pretty form | identical shape, empty form and pretty form | same | `03-pq-traits.md`, E115 |
| DPQ Debug shape | a bare map `{Index(k): (item, priority), …}`; empty: `{}` | identical shape | same | `05-dpq-traits.md`, E118 |
| Meaning of `Index(k)` | the element's position in iteration order | identical | same | E114, E117 |
| Order of Debug entries | the target's heap arrangement (first entry is the max for PQ, the min for DPQ) | heapdex's heap arrangement | differs | the output for the same queue is a permutation of the target's. E114, E116, E117, E119 |

## serde

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| Wire form | `Seq { len: Some(n) }` of `Tuple { len: 2 }` (item, priority), `SeqEnd`; identical for PQ and DPQ | identical token stream | same | passes `serde_test::assert_tokens` both ways. E124, E125 |
| Element order on the wire | iteration order (so JSON for pushes a3 b1 c2 is `[["a",3],["b",1],["c",2]]`) | identical | same | E120, E121, E122, E123 |
| Cross-type loading | a PQ's serialized form loads into a DPQ and back | identical | same | `05-dpq-traits.md` |
| Accepted input | any sequence of 2-tuples, length hint optional, inner sequences allowed; heap order rebuilt | identical | same | E126, E127, E128 |
| `expecting` text | `A priority queue` (capital A), e.g. `invalid type: map, expected A priority queue` | identical | same | E129, E130 |
| Errors for malformed elements | serde's own tuple messages (`invalid length 1, expected a tuple of size 2`, trailing characters, map instead of tuple) | identical | same | E131, E132, E133 |
| A repeated item in the input | panics with `called Option::unwrap() on a None value` | accepted; the last pair wins (item and priority), like `FromIterator` | differs | target defect. E134, E135 |

## Duplicates in bulk operations

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `push` on a present item | new priority, stored item kept, slot kept | identical | same | E01, E02, E09 |
| `From<Vec<(I, P)>>` | first pair wins (item and priority) | identical | same | E70 to E73, E75, E77 |
| `FromIterator` / `collect()` | last pair wins (item and priority), slot of the first occurrence | identical | same | E69, E74, E76 |
| `extend` | each pair acts as `push`: stored item kept, last priority wins | identical | same | E68, E78, E79, E87 |
| `append` | for a shared item, `other`'s copy (item and priority) wins only when `other.len() > self.len()`; otherwise `self`'s; `other` ends empty; resulting order: the longer queue's elements first, then the other's new items in its order (`removal-order.md`) | identical | same | E81 to E86 |

## Equality, traits, auto traits

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `PartialEq` semantics | same length and an equal priority for every item; order and hasher ignored | identical | same | E89 to E93 |
| Queue auto traits | `Send`, `Sync`, `Unpin`, `UnwindSafe`, `RefUnwindSafe` each iff `I`, `P` and `H` have it | identical | same | `03-pq-traits.md`, `05-dpq-traits.md` |
| Iterator auto traits | as listed per type in `06-iterators-and-errors.md` (`IterMut`, `ExtractIf` are `!UnwindSafe`) | identical | same | [iterators](iterators.md) |
| Traits not implemented | no `Copy`, `Hash`, `PartialOrd`, `Ord`, `Index`, `From<[(I, P); N]>`, `From<BinaryHeap>`, `From<HashMap>`, `From<IndexMap>`, `Extend<(&I, &P)>`; iterators lack `Clone`, `Debug`, `Default` | none of these are part of the compatibility surface | same | `03-pq-traits.md`, `06-iterators-and-errors.md` |

## Mutation through references, panics, layout

Capacity numbers and the `reserve` overflow message differ too; those rows sit with the
methods (`capacity`, `reserve`) in the [PQ](pq-methods.md) and [DPQ](dpq-methods.md) tables.

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| Changing an item's `Hash`/`Eq` through `&mut I` | a logic error, not undefined behaviour | identical | same | `00-overview.md` |
| Writing priorities through `iter_mut`, `retain_mut`, `extract_if`, `pop_if` | allowed; heap repaired afterwards | identical | same | E44, E60, E63, E64 |
| References from `iter_mut` outliving the iterator | they can, and a priority written after the drop is not re-heapified (issue #83, open, filed as a soundness bug) | same signature; the order is rebuilt lazily by the next operation that needs it, after the borrow has ended, so such writes are taken into account | differs | `00-overview.md` defect 6 |
| A panicking user `Ord`, `Hash`, `Eq` or closure, caught by the caller | can leave the queue inconsistent so that later calls index out of bounds (issue #86) | the queue stays memory-safe and internally consistent; heap order may be wrong after the caught panic | differs | `00-overview.md` defect 5 |
| Heap structure | a heap of indexes over an index map, per its docs (both queues) | 4-ary heap (PQ) and min-max heap (DPQ) | differs | visible only through tie order and Debug entry order |
