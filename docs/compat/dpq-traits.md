# DoublePriorityQueue: trait implementations (12 std + 2 serde)

Part of the [compatibility table](../COMPAT.md). Headers follow
`docs/spec/05-dpq-traits.md`; heapdex keeps each of them, including the one place where
the DPQ bounds differ from the PQ ones (`Debug` has no `H: Debug` bound here).

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `Clone` | `I: Clone, P: Clone, H: Clone`; deep copy | identical | same | `05-dpq-traits.md` |
| `Debug` | `I: Hash + Eq + Debug, P: Ord + Debug`, no `H` bound; a bare map `{Index(k): (item, priority), …}`, entries in the target's heap arrangement | same bounds and same shape; entries listed in heapdex's own min-max heap arrangement | differs | keys `Index(k)` still give each element's iteration position. E117, E118, E119 |
| `Default` | `I: Hash + Eq, P: Ord, H: BuildHasher + Default`; empty | identical | same | `05-dpq-traits.md` |
| `PartialEq<DoublePriorityQueue<I, P2, H2>>` | cross-priority and cross-hasher; same length and same priority per item | identical | same | E92 |
| `Eq` | `I: Hash + Eq, P: Ord, H: BuildHasher` | identical | same | `05-dpq-traits.md` |
| `Extend<(I, P)>` | each pair acts like `push` | identical | same | E87 |
| `FromIterator<(I, P)>` | last pair wins for a repeated item, slot of the first occurrence | identical rule | same | E76 |
| `From<Vec<(I, P)>>` | first pair wins for a repeated item | identical rule | same | E75, E77 |
| `From<PriorityQueue<I, P, H>>` | same elements, same iteration order | identical | same | E94 |
| `IntoIterator for DoublePriorityQueue` | `Item = (I, P)`, `IntoIter = core_iterators::IntoIter<I, P>` | identical | same | `05-dpq-traits.md` |
| `IntoIterator for &DoublePriorityQueue` | `Item = (&I, &P)`, `IntoIter = Iter<'a, I, P>` | identical | same | `05-dpq-traits.md` |
| `IntoIterator for &mut DoublePriorityQueue` | `Item = (&mut I, &mut P)`, `IntoIter = IterMut<'a, I, P, H>` (the DPQ one) | identical | same | the iterator's own defects: see [iterators](iterators.md) |
| `Serialize` (feature `serde`) | wire form identical to PQ | identical | same | a PQ's bytes load into a DPQ and back. E121, E124 |
| `Deserialize<'de>` (feature `serde`) | same as PQ, `expected A priority queue`, panics on a repeated item | same as PQ; a repeated item: last pair wins | differs | E127, E128, E134, E135 |

Auto traits and traits not implemented are covered in [behaviours](behaviours.md).
