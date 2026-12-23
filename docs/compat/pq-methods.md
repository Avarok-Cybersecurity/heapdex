# PriorityQueue: inherent methods (39)

Part of the [compatibility table](../COMPAT.md). Every method keeps the target's
signature and sits in an impl block with the target's bounds, so code that compiles
against priority-queue 2.7.0 compiles against heapdex. Block names follow
`docs/spec/01-pq-construct-and-query.md`:

- **B-std**: `impl<I, P> PriorityQueue<I, P>` with `P: Ord, I: Hash + Eq`, only under `std`.
- **B-defh**: `P: Ord, I: Hash + Eq, H: BuildHasher + Default`.
- **B-h** / **B-full**: `P: Ord, I: Hash + Eq, H: BuildHasher` (two blocks, same bounds).
- **B-none**: no bounds. **B-ord**: `P: Ord` only.

Lookups take `item: &Q` with `Q: ?Sized + Equivalent<I> + Hash`; the probe only finds the
element and never replaces the stored item. "Tie" below means which of several elements
with equal priority comes first; that order is unspecified in both crates (see
[behaviours](behaviours.md)).

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `new()` | B-std; empty, `RandomState` | identical | same | `01-pq-construct-and-query.md`, E106, E137 |
| `with_capacity(capacity)` | B-std; room for at least `capacity`; 0 allocates nothing | identical guarantee | same | the exact number `capacity()` then reports is in the `capacity` row. E106 |
| `with_default_hasher()` | B-defh; empty, `H::default()` | identical | same | `01-pq-construct-and-query.md` |
| `with_capacity_and_default_hasher(capacity)` | B-defh | identical | same | `01-pq-construct-and-query.md` |
| `const fn with_hasher(hash_builder)` | B-h; `const fn`, usable in a `static` | identical, also `const fn` | same | `01-pq-construct-and-query.md` |
| `with_capacity_and_hasher(capacity, hash_builder)` | B-h | identical | same | `01-pq-construct-and-query.md` |
| `capacity()` | B-none; a lower bound on elements that fit without reallocating; observed 0 / 10 / 112 / 2 / 7 | B-none; same lower-bound guarantee, own numbers | differs | only the `>=` guarantees are contract; exact counts depend on the storage. E106, E107 |
| `shrink_to_fit()` | B-none; shrinks as far as it can | identical | same | resulting capacity number: see `capacity`. E107 |
| `reserve(additional)` | B-none; afterwards `capacity() >= len() + additional`; panics on overflow with `Hash table capacity overflow` | same guarantee; panics on overflow with heapdex's own message | differs | callers can rely on the panic, not on its text. E112 |
| `reserve_exact(additional)` | B-none; as `reserve` without deliberate slack | identical guarantee | same | E107 |
| `try_reserve(additional)` | B-none; `Result<(), TryReserveError>`; `Err` instead of panicking | identical | same | the error's Debug text: see [iterators and errors](iterators.md). E108, E111 |
| `try_reserve_exact(additional)` | B-none; fallible `reserve_exact` | identical | same | E110 |
| `len()` | B-none | identical | same | E18 |
| `is_empty()` | B-none | identical | same | E18 |
| `peek()` | B-none (no `P: Ord` needed); greatest pair, `None` when empty, O(1) | identical | same | tie: which equal-max pair. E18, E26 |
| `iter()` | B-none; `core_iterators::Iter`, insertion order with swap-with-last on removal | identical order | same | E32, E33, E35 |
| `get_priority(item)` | B-h; `Option<&P>` | identical | same | E19, E98, E99 |
| `contains(item)` | B-h; `bool` | identical | same | E19, E98 |
| `get(item)` | B-h; the stored item (not the probe) and its priority | identical | same | E19 |
| `peek_mut()` | B-full; `Option<(&mut I, &P)>` for the max; priority read-only | identical | same | changing the item's `Hash`/`Eq` is a logic error in both. E18, E100 |
| `get_mut(item)` | B-full; `Option<(&mut I, &P)>` | identical | same | E19, E100 |
| `push(item, priority)` | B-full; absent: insert, `None`; present: new priority, `Some(old)`, stored item kept, slot kept | identical | same | `02-pq-mutation.md`, E01, E02 |
| `push_increase(item, priority)` | B-full; raises only when old `<` new, `Some(old)`; otherwise `Some(priority)` back; absent: insert, `None` | identical | same | E03, E04, E07 |
| `push_decrease(item, priority)` | B-full; mirror image of `push_increase` | identical | same | E05, E06, E07 |
| `change_priority(item, new_priority)` | B-full; `Some(old)` (also when equal); absent: `None`, nothing inserted | identical; slot unchanged | same | E10, E12, E15, E16 |
| `change_priority_by(item, priority_setter)` | B-full; `true` after calling the closure once; absent: `false`, closure not called | identical | same | E11, E13, E14 |
| `pop()` | B-ord; removes and returns the max | identical | same | tie: which equal-max pair. E22, E23, E24 |
| `pop_if(predicate)` | B-full; empty: `None`, predicate not called; refuses: element kept, heap repaired if the predicate changed its priority | identical | same | E20, E64, E65 |
| `remove(item)` | B-full; stored item and priority, `None` if absent; last element takes the slot | identical | same | E22, E35 |
| `clear()` | B-none | identical | same | E96 |
| `drain()` | B-none; empties the queue, yields in iteration order; queue empty even if dropped early | identical | same | E47, E48 |
| `retain(predicate)` | B-full; `FnMut(&I, &P) -> bool`, visits in iteration order | identical | same | E38, E59 |
| `retain_mut(predicate)` | B-full; priorities written by the predicate are kept and the heap repaired | identical | same | E60 |
| `extract_if(predicate)` | B-full; lazy; yields and removes matches; heap repaired on drop; unvisited elements stay | identical; a leaked `ExtractIf` leaves the queue memory-safe (heap order may be wrong) | same | E61, E62, E63 |
| `append(other)` | B-full; `other` emptied; for shared items `other`'s copy wins only when `other.len() > self.len()` | identical rule | same | E81, E82, E83, E84 |
| `into_sorted_vec()` | B-ord; items highest to lowest | identical | same | tie order differs, see behaviours. E25, E37 |
| `into_sorted_iter()` | B-ord; `IntoSortedIter`, pops highest first | identical | same | E27, E43 |
| `into_vec()` | B-none; items in iteration order | identical order | same | E34 |
| `iter_mut()` | B-ord; `IterMut`, priorities writable, full heap rebuild when dropped | identical | same | E44, E45, E46; reference-lifetime caveat in behaviours |

Methods the target does not have (`peek_min`, `pop_min`, `entry`, `PeekMut` and so on, listed
in `02-pq-mutation.md`) are not part of this table; anything heapdex adds beyond the 39 is
outside the compatibility surface.
