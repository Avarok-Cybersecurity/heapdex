# DoublePriorityQueue<I, P, H>: methods

`pub struct DoublePriorityQueue<I, P, H = RandomState>` (default only under `std`). Same
element model as `PriorityQueue` (unique items, priority per item) but both the minimum and
the maximum can be peeked and popped. Where a method has the same name and contract as on
`PriorityQueue`, this file says "as PQ" and only lists differences; see files 01 and 02.

Impl blocks (bounds), named for reference:

| Block | Bounds |
|---|---|
| D-std | `impl<I, P> DoublePriorityQueue<I, P>` where `P: Ord, I: Hash + Eq` (std only) |
| D-defh | `impl<I, P, H>` where `P: Ord, I: Hash + Eq, H: BuildHasher + Default` |
| D-h | `impl<I, P, H>` where `P: Ord, I: Hash + Eq, H: BuildHasher` |
| D-none | `impl<I, P, H>` (no bounds) |
| D-ord | `impl<I, P, H>` where `P: Ord` |
| D-hash | `impl<I, P, H>` where `H: BuildHasher` (only `peek_min_mut`) |
| D-ordh | `impl<I, P, H>` where `P: Ord, H: BuildHasher` (only `peek_max_mut`) |
| D-full | `impl<I, P, H>` where `P: Ord, I: Hash + Eq, H: BuildHasher` |

**Block differences from PQ** (callers can notice): `into_vec` and `clear` need D-full
here (no bounds on PQ); `peek_min` needs no bounds while `peek_max` needs `P: Ord`;
`peek_min_mut` needs only `H: BuildHasher`; `peek_max_mut` needs `P: Ord, H: BuildHasher`.

## Constructors (as PQ)

| Signature | Block |
|---|---|
| `pub fn new() -> Self` | D-std |
| `pub fn with_capacity(capacity: usize) -> Self` | D-std |
| `pub fn with_default_hasher() -> Self` | D-defh |
| `pub fn with_capacity_and_default_hasher(capacity: usize) -> Self` | D-defh |
| `pub const fn with_hasher(hash_builder: H) -> Self` | D-h (`const fn`) |
| `pub fn with_capacity_and_hasher(capacity: usize, hash_builder: H) -> Self` | D-h |

## Capacity and size (as PQ, block D-none)

`pub fn capacity(&self) -> usize`, `pub fn shrink_to_fit(&mut self)`,
`pub fn reserve(&mut self, additional: usize)` (panics on `usize` overflow),
`pub fn reserve_exact(&mut self, additional: usize)`,
`pub fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError>`,
`pub fn try_reserve_exact(&mut self, additional: usize) -> Result<(), TryReserveError>`,
`pub fn len(&self) -> usize`, `pub fn is_empty(&self) -> bool`.

## Iteration (D-none / D-ord)

| Signature | Block | Notes |
|---|---|---|
| `pub fn iter(&self) -> Iter<'_, I, P>` | D-none | shared `core_iterators::Iter`; same insertion/swap order as PQ |
| `pub fn drain(&mut self) -> Drain<'_, I, P>` | D-none | as PQ |
| `pub fn iter_mut(&mut self) -> IterMut<'_, I, P, H>` | D-ord | DPQ's own `IterMut`; heap rebuilt on drop; **defects** in 2.7.0: `next_back` broken, `len()` stuck at the starting length (file 06) |

## Both ends

| Signature | Block | Returns |
|---|---|---|
| `pub fn peek_min(&self) -> Option<(&I, &P)>` | D-none | lowest-priority pair; O(1) |
| `pub fn peek_max(&self) -> Option<(&I, &P)>` | D-ord | greatest-priority pair; O(1) |
| `pub fn peek_min_mut(&mut self) -> Option<(&mut I, &P)>` | D-hash | min pair, mutable item; O(1) |
| `pub fn peek_max_mut(&mut self) -> Option<(&mut I, &P)>` | D-ordh | max pair, mutable item; O(1) |
| `pub fn pop_min(&mut self) -> Option<(I, P)>` | D-ord | remove and return min; `None` if empty |
| `pub fn pop_max(&mut self) -> Option<(I, P)>` | D-ord | remove and return max; `None` if empty |
| `pub fn pop_min_if<F>(&mut self, f: F) -> Option<(I, P)> where F: FnOnce(&mut I, &mut P) -> bool` | D-full | as PQ `pop_if` but on the min (parameter named `f`) |
| `pub fn pop_max_if<F>(&mut self, f: F) -> Option<(I, P)> where F: FnOnce(&mut I, &mut P) -> bool` | D-full | as PQ `pop_if` on the max |

With one element, `peek_min` and `peek_max` return the same pair. Empty queue: all of the
above return `None`, predicates not called.

`pop_min_if` refusing after raising the min's priority repairs order (observed: queue
a3 b1 c2 d5 e4, predicate sets b → 100 and returns false: `peek_max` = b100, `peek_min` = c2).

## Consuming (D-ord / D-full)

| Signature | Block | Result |
|---|---|---|
| `pub fn into_ascending_sorted_vec(self) -> Vec<I>` | D-ord | items lowest → highest priority |
| `pub fn into_descending_sorted_vec(self) -> Vec<I>` | D-ord | items highest → lowest priority |
| `pub fn into_sorted_iter(self) -> IntoSortedIter<I, P, H>` | D-ord | **ascending** (min first; opposite of PQ). Double-ended: `next_back` takes the max; `.rev()` gives descending |
| `pub fn into_vec(self) -> Vec<I>` | D-full | items unordered (observed iteration order) |

There is **no** `into_sorted_vec` on `DoublePriorityQueue`, no `peek`, no `pop`, no
`pop_if`.

## Insert, change, lookup, remove (block D-full, contracts as PQ)

| Signature |
|---|
| `pub fn push(&mut self, item: I, priority: P) -> Option<P>` |
| `pub fn push_increase(&mut self, item: I, priority: P) -> Option<P>` |
| `pub fn push_decrease(&mut self, item: I, priority: P) -> Option<P>` |
| `pub fn change_priority<Q>(&mut self, item: &Q, new_priority: P) -> Option<P> where Q: ?Sized + Equivalent<I> + Hash` |
| `pub fn change_priority_by<Q, F>(&mut self, item: &Q, priority_setter: F) -> bool where Q: ?Sized + Equivalent<I> + Hash, F: FnOnce(&mut P)` |
| `pub fn get_priority<Q>(&self, item: &Q) -> Option<&P> where Q: ?Sized + Equivalent<I> + Hash` |
| `pub fn contains<Q>(&self, item: &Q) -> bool where Q: ?Sized + Equivalent<I> + Hash` |
| `pub fn get<Q>(&self, item: &Q) -> Option<(&I, &P)> where Q: ?Sized + Equivalent<I> + Hash` |
| `pub fn get_mut<Q>(&mut self, item: &Q) -> Option<(&mut I, &P)> where Q: ?Sized + Equivalent<I> + Hash` |
| `pub fn remove<Q>(&mut self, item: &Q) -> Option<(I, P)> where Q: ?Sized + Equivalent<I> + Hash` |
| `pub fn retain<F>(&mut self, predicate: F) where F: FnMut(&I, &P) -> bool` |
| `pub fn retain_mut<F>(&mut self, predicate: F) where F: FnMut(&mut I, &mut P) -> bool` |
| `pub fn extract_if<F>(&mut self, predicate: F) -> ExtractIf<'_, I, P, F, H> where F: FnMut(&mut I, &mut P) -> bool` |
| `pub fn clear(&mut self)` |
| `pub fn append(&mut self, other: &mut Self)` |

Observed: duplicate `push` keeps the stored item value and returns the old priority;
`push_increase` with a lower value returns `Some(arg)`; `push_decrease` with a higher value
returns `Some(arg)`; absent-item `change_priority` → `None`, `change_priority_by` → `false`,
`remove` → `None`; `append` follows the same length rule as PQ (other strictly longer →
other's copies win).

## Method count (DoublePriorityQueue inherent)

Constructors 6; capacity 6; size 2; iteration 3 (`iter`, `drain`, `iter_mut`); ends 8
(`peek_min`, `peek_max`, `peek_min_mut`, `peek_max_mut`, `pop_min`, `pop_max`,
`pop_min_if`, `pop_max_if`); consuming 4; D-full table 15. **Total 44.**
