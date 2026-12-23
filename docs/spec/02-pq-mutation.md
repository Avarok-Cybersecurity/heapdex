# PriorityQueue<I, P, H>: mutation

Block names refer to the table in `01-pq-construct-and-query.md`. Lookup parameters are
always `item: &Q` with `Q: ?Sized + Equivalent<I> + Hash` (`equivalent::Equivalent`). The
probe is used only to find the element; it never replaces the stored item.

## Insert family (block B-full)

### `pub fn push(&mut self, item: I, priority: P) -> Option<P>`
- Absent item: insert, return `None`.
- Present item (by `Eq`): set its priority to `priority` (up or down, or equal), return
  `Some(old_priority)`. The **stored item is kept**; the `item` argument is dropped
  (observed with an item type whose `Eq` ignores a payload field: the original payload
  survives). `len()` unchanged. Iteration slot unchanged.
- Docs: O(log N).

### `pub fn push_increase(&mut self, item: I, priority: P) -> Option<P>`
- Absent: insert, `None`.
- Present with old `<` new: priority becomes new, returns `Some(old)`; stored item kept.
- Present with old `>=` new (equal included): nothing changes, returns `Some(priority)`
  (the argument handed back).
- O(log N).

### `pub fn push_decrease(&mut self, item: I, priority: P) -> Option<P>`
- Mirror image: lowers only when old `>` new, returning `Some(old)`; otherwise returns
  `Some(priority)` unchanged; absent → insert, `None`. O(log N).

Callers cannot tell from the return value alone whether a change happened (both cases are
`Some`); that is the target's contract and must be kept.

## Changing priority (block B-full)

### `pub fn change_priority<Q>(&mut self, item: &Q, new_priority: P) -> Option<P>`
- Present: set the new priority, return `Some(old)` (also when old == new).
- Absent: return `None`, **do not insert**, `new_priority` is dropped.
- Docs: lookup O(1) via hashing, the operation O(log N).

### `pub fn change_priority_by<Q, F>(&mut self, item: &Q, priority_setter: F) -> bool` where `F: FnOnce(&mut P)`
- Present: call `priority_setter` once with `&mut` to the stored priority, restore heap
  order, return `true` (also when the closure changes nothing).
- Absent: return `false`; the closure is **not called** (observed).
- Docs: O(log N) worst case. (Returns `bool` since 1.3.0.)

## Removal (block B-ord unless stated)

### `pub fn pop(&mut self) -> Option<(I, P)>` — block B-ord (`P: Ord` only)
Removes and returns the max pair; `None` when empty.

### `pub fn pop_if<F>(&mut self, predicate: F) -> Option<(I, P)>` where `F: FnOnce(&mut I, &mut P) -> bool` — block B-full
- Empty queue: returns `None`, predicate **not called** (observed).
- Otherwise calls the predicate once on the current max pair with mutable access to both.
  `true`: remove and return the pair, carrying any priority the predicate wrote.
  `false`: return `None`, keep the element, and if the predicate changed the priority the
  heap order is restored (observed: queue a1 b5, predicate sets b to 0 and refuses →
  `peek` = a1). Since 2.2.0.

### `pub fn remove<Q>(&mut self, item: &Q) -> Option<(I, P)>` — block B-full
Removes the element and returns the stored item and its priority; `None` if absent.
Docs: O(log N) worst case.

### `pub fn clear(&mut self)` — block B-none
Drops every element. Capacity behaviour not specified.

### `pub fn drain(&mut self) -> Drain<'_, I, P>` — block B-none
Empties the queue and returns an iterator over the removed pairs in arbitrary order
(observed: iteration order, see file 01). If the `Drain` is dropped early the remaining
elements are dropped; the queue is empty either way (observed `len() == 0` after taking one
element and dropping the iterator). `Drain` is double-ended and exact-size. Since 2.1.0.

### `pub fn retain<F>(&mut self, predicate: F)` where `F: FnMut(&I, &P) -> bool` — block B-full
Keeps only elements for which the predicate is `true`. Visit order arbitrary (observed:
iteration order). Since 2.3.0.

### `pub fn retain_mut<F>(&mut self, predicate: F)` where `F: FnMut(&mut I, &mut P) -> bool` — block B-full
As `retain`, with mutable access. A kept element keeps whatever priority the predicate
wrote, and heap order is repaired afterwards (observed: setting a1 → 50 inside the
predicate makes `a` the new max).

### `pub fn extract_if<F>(&mut self, predicate: F) -> ExtractIf<'_, I, P, F, H>` where `F: FnMut(&mut I, &mut P) -> bool` — block B-full
Lazy iterator: each `next()` advances through the elements (arbitrary order) and yields
`(I, P)` for the next one whose predicate returns `true`, removing it from the queue.
Priorities written by the predicate are kept: on extracted pairs (the yielded priority is
the updated one) and on retained ones. Heap order is repaired when the `ExtractIf` is
**dropped**. Elements not yet visited when the iterator is dropped stay in the queue,
untested (observed: first match yielded, drop, the rest remain and pop in order). Since
2.4.0. Behaviour if the `ExtractIf` is leaked (`mem::forget`): not documented; heapdex must
remain memory-safe (heap order may be wrong).

## Bulk transfer (block B-full)

### `pub fn append(&mut self, other: &mut Self)`
Moves every element of `other` into `self`; `other` is empty afterwards. Items present in
both end up once. Which copy survives (item value and priority) depends on lengths, as the
docs warn. Observed rule:

- `other.len() > self.len()`: the copy from `other` wins (its item value and its
  priority); the elements unique to `self` are added.
- `other.len() <= self.len()` (equal included): the copy in `self` wins.

## Consuming conversions (block B-ord unless stated)

| Signature | Block | Result |
|---|---|---|
| `pub fn into_sorted_vec(self) -> Vec<I>` | B-ord | items from highest to lowest priority (heap sort per docs); priorities discarded |
| `pub fn into_sorted_iter(self) -> IntoSortedIter<I, P, H>` | B-ord | iterator popping from highest to lowest, yields `(I, P)` |
| `pub fn into_vec(self) -> Vec<I>` | B-none | items, unordered (observed: iteration order) |

## Mutable iteration (block B-ord)

### `pub fn iter_mut(&mut self) -> IterMut<'_, I, P, H>`
Yields `(&mut I, &mut P)` in arbitrary order (observed: iteration order). Writing
priorities is allowed. When the `IterMut` is dropped the whole heap order is rebuilt, even
if nothing changed and even if the iterator was not exhausted (observed: setting only the
first-yielded priority to 100 then dropping → that item is the max). Docs: the rebuild
compares priorities and moves nothing when nothing changed. Writing item `Hash`/`Eq` is a
logic error. Caveat on references outliving the iterator: see 00-overview, defect 6.

`IntoIterator for &mut PriorityQueue` gives the same `IterMut`, so
`for (_, p) in &mut q { *p *= 10 }` rescales and repairs.

## Methods that do NOT exist (do not add under these names for compatibility claims)

No `peek_min`/`pop_min` on `PriorityQueue`; no `remove_by`, `entry`, `into_sorted_iter_rev`,
`iter_sorted`, `update`, `set_priority`, `push_or_update`; no `PeekMut` guard type; no
`truncate`, `split_off`, `into_inner`, `as_slice`, `hasher()` accessor. (heapdex may add
extras, but the compatibility surface is exactly the methods in files 01 and 02.)

## Method count (PriorityQueue inherent)

Constructors 6; capacity 6 (`capacity`, `shrink_to_fit`, `reserve`, `reserve_exact`,
`try_reserve`, `try_reserve_exact`); size 2; read 5 (`peek`, `iter`, `get_priority`,
`contains`, `get`); mutable access 2 (`peek_mut`, `get_mut`); insert 3; change 2; removal 8
(`pop`, `pop_if`, `remove`, `clear`, `drain`, `retain`, `retain_mut`, `extract_if`); bulk 1
(`append`); consuming 3; `iter_mut` 1. **Total 39.**
