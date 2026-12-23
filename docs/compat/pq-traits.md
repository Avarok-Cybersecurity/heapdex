# PriorityQueue: trait implementations (12 std + 2 serde)

Part of the [compatibility table](../COMPAT.md). Each impl keeps the target's header (type
parameters and where clause), so trait bounds written against priority-queue 2.7.0 are
satisfied by heapdex in exactly the same cases. Headers are in
`docs/spec/03-pq-traits.md`; formats and duplicate rules are detailed in
[behaviours](behaviours.md).

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `Clone` | `I: Clone, P: Clone, H: Clone`; deep copy | identical bounds and copy | same | E96 |
| `Debug` | `I: Debug, P: Debug, H: Debug`; `PriorityQueue { store: {Index(k): (item, priority), …} }`, entries in the target's heap arrangement | same bounds and same shape; entries listed in heapdex's own heap arrangement | differs | entry order is a by-product of the heap layout; keys `Index(k)` still give each element's iteration position. `03-pq-traits.md`, E114, E115, E116 |
| `Default` | `I: Hash + Eq, P: Ord, H: BuildHasher + Default`; empty, no `P: Default` | identical | same | E97 |
| `PartialEq<PriorityQueue<I, P2, H2>>` | cross-priority and cross-hasher; equal iff same length and every item has an equal priority in the other | identical bounds and rule | same | insertion order, heap layout and hasher type do not matter. E89, E90, E91, E93 |
| `Eq` | `I: Hash + Eq, P: Ord, H: BuildHasher` | identical | same | `03-pq-traits.md` |
| `Extend<(I, P)>` | each pair acts like `push`: later priority wins, stored item kept | identical | same | E68, E78, E79 |
| `FromIterator<(I, P)>` | `H: BuildHasher + Default`; for a repeated item the last pair wins (item and priority), slot of the first occurrence | identical rule | same | E69, E74, E76 |
| `From<Vec<(I, P)>>` | `H: BuildHasher + Default`; for a repeated item the first pair wins, later ones dropped | identical rule | same | the opposite of `FromIterator`, kept on purpose. E70, E71, E72, E73, E77 |
| `From<DoublePriorityQueue<I, P, H>>` | same elements, same iteration order | identical | same | E95 |
| `IntoIterator for PriorityQueue` | `Item = (I, P)`, `IntoIter = core_iterators::IntoIter<I, P>`, iteration order | identical | same | E34 |
| `IntoIterator for &PriorityQueue` | `Item = (&I, &P)`, `IntoIter = Iter<'a, I, P>` | identical | same | `03-pq-traits.md` |
| `IntoIterator for &mut PriorityQueue` | `Item = (&mut I, &mut P)`, `IntoIter = IterMut<'a, I, P, H>`, heap rebuilt on drop | identical | same | E46 |
| `Serialize` (feature `serde`) | `I: Hash + Eq + Serialize, P: Ord + Serialize, H: BuildHasher`; a sequence of `(item, priority)` tuples in iteration order | identical bounds and wire form | same | E120, E122, E123, E124, E125 |
| `Deserialize<'de>` (feature `serde`) | `H: BuildHasher + Default`; any sequence of 2-tuples; a repeated item panics | identical bounds, wire form and error texts; a repeated item is accepted and the last pair wins, as with `FromIterator` | differs | the target's panic is a defect, so no correct caller depends on it. E126 to E135 |

Traits the target does not implement for this type (`Hash`, `PartialOrd`, `Ord`, `Index`,
`Copy`, `From<[(I, P); N]>`, `From<HashMap>` and others) are listed once, under
[behaviours](behaviours.md).
