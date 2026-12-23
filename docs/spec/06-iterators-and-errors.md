# Iterator types and TryReserveError

## Shared iterators: `priority_queue::core_iterators`

| Type | Declaration | Item | Made by |
|---|---|---|---|
| `Iter` | `pub struct Iter<'a, I: 'a, P: 'a>` | `(&'a I, &'a P)` | `iter()`, `&q` into_iter (both queues) |
| `IntoIter` | `pub struct IntoIter<I, P>` | `(I, P)` | `into_iter()` (both queues) |
| `Drain` | `pub struct Drain<'a, I: 'a, P: 'a>` | `(I, P)` | `drain()` (both queues) |

Trait impls (exact headers):

- `impl<'a, I: 'a, P: 'a> Iterator for Iter<'a, I, P>`, `impl<I, P> DoubleEndedIterator for Iter<'_, I, P>`,
  `impl<I, P> ExactSizeIterator for Iter<'_, I, P>`, `impl<I, P> FusedIterator for Iter<'_, I, P>`
- `impl<I, P> Iterator for IntoIter<I, P>`, `DoubleEndedIterator`, `ExactSizeIterator`,
  `FusedIterator` (all `impl<I, P> … for IntoIter<I, P>`)
- `impl<'a, I: 'a, P: 'a> Iterator for Drain<'a, I, P>`, `impl<I, P> DoubleEndedIterator for Drain<'_, I, P>`,
  `ExactSizeIterator`, `FusedIterator` (same shape as `Iter`)

None of them implements `Clone`, `Debug` or `Default` (so `q.iter().clone()` does not
compile on the target; heapdex may add these). Auto traits: `Iter` is `Send`/`Sync` iff
`I: Sync, P: Sync`; `IntoIter` and `Drain` are `Send` iff `I: Send, P: Send`, `Sync` iff
`I: Sync, P: Sync`.

Order: iteration order (file 01); `next_back` walks it from the end; `rev()` is the exact
reverse. `len()` is exact and decreases by one per item taken from either end (observed
3 → 2). `size_hint()` returns `(0, None)` always (observed for every iterator in the
crate except DPQ `ExtractIf`, which I did not probe) — the target overrides `len` but not `size_hint`. heapdex should return the exact
`(n, Some(n))`; nothing correct can depend on `(0, None)`.

## PriorityQueue iterators: `priority_queue::priority_queue::iterators`

| Type | Declaration | Item |
|---|---|---|
| `IterMut` | `pub struct IterMut<'a, I: 'a, P, H: 'a = RandomState> where P: Ord + 'a` | `(&'a mut I, &'a mut P)` |
| `IntoSortedIter` | `pub struct IntoSortedIter<I, P, H = RandomState>` | `(I, P)` |
| `ExtractIf` | `pub struct ExtractIf<'a, I: 'a, P, F, H: 'a = RandomState> where P: Ord + 'a` | `(I, P)` |

- `impl<'a, I: 'a, P, H> Iterator for IterMut<'a, I, P, H> where P: Ord + 'a, H: BuildHasher + 'a`
- `impl<'a, I: 'a, P, H: 'a> Drop for IterMut<'a, I, P, H> where P: Ord + 'a` — rebuilds heap order
- `impl<I, P, H> Iterator for IntoSortedIter<I, P, H> where P: Ord` — highest first
- `impl<'a, I: 'a, P, F, H> Iterator for ExtractIf<'a, I, P, F, H> where P: Ord + 'a, F: FnMut(&mut I, &mut P) -> bool, H: BuildHasher + 'a`
- `impl<'a, I: 'a, P, F, H: 'a> Drop for ExtractIf<'a, I, P, F, H> where P: Ord + 'a` — rebuilds heap order

These three implement **only** `Iterator` (+ `Drop` where listed): no `DoubleEndedIterator`,
no `ExactSizeIterator`, no `FusedIterator`, no `Debug`, no `Clone`. (`IntoSortedIter`
observed to keep returning `None` after exhaustion anyway.) Auto traits: `Send`/`Sync` iff
`I`, `P`, `H` (and `F` for `ExtractIf`) are; `IterMut` and `ExtractIf` are `!UnwindSafe`
(they hold `&mut`), `RefUnwindSafe` iff the parts are.

Drop-time behaviour:

- `IterMut`: on drop, heap order is recomputed from current priorities, whether or not
  the iterator was exhausted and whether or not anything changed.
- `ExtractIf`: each `next()` advances to the next element whose predicate is true, removes
  and yields it; on drop, heap order is recomputed (predicates may have changed priorities
  of retained elements). Elements not reached before drop are neither tested nor removed.
- `IntoSortedIter`: owns the queue; dropping it drops the rest.

## DoublePriorityQueue iterators: `priority_queue::double_priority_queue::iterators`

| Type | Declaration | Item |
|---|---|---|
| `IterMut` | `pub struct IterMut<'a, I: 'a, P, H: 'a = RandomState> where P: Ord + 'a` | `(&'a mut I, &'a mut P)` |
| `IntoSortedIter` | `pub struct IntoSortedIter<I, P, H = RandomState> where P: Ord` | `(I, P)` |
| `ExtractIf` | `pub struct ExtractIf<'a, I: 'a, P, F, H: 'a = RandomState> where P: Ord + 'a` | `(I, P)` |

- `IterMut`: `Iterator` and `DoubleEndedIterator` (`where P: Ord + 'a, H: BuildHasher + 'a`),
  `ExactSizeIterator` and `FusedIterator` (`impl<I, P, H> … for IterMut<'_, I, P, H> where P: Ord, H: BuildHasher`),
  `Drop` (rebuild, `where P: Ord + 'a`).
- `IntoSortedIter`: `Iterator`, `DoubleEndedIterator` (`fn next_back(&mut self) -> Option<(I, P)>`),
  `ExactSizeIterator`, `FusedIterator`, all `impl<I, P, H> … where P: Ord`. `next` pops the
  min, `next_back` pops the max; they can be interleaved; `len()` is exact.
- `ExtractIf`: `Iterator` + `Drop`, same bounds and behaviour as PQ's.

Observed `IntoSortedIter` session on pushes a3 b1 c2 d5 e4: `len` 5, `next` (b,1),
`next_back` (d,5), `next` (c,2), `len` 2, `next_back` (e,4), `next` (a,3), `next` None,
`next_back` None. `.rev()` → `[(d,5),(e,4),(a,3),(c,2),(b,1)]`.

**2.7.0 defects in DPQ `IterMut`** (issues #80, #81; fixed upstream after 2.7.0; tests
written against fixed behaviour may exist upstream later, not in the 2.7.0 suite):

- `next_back()` as the first call: debug build panics `attempt to subtract with overflow`;
  release build returns the *first* element in iteration order, and `.rev().collect()`
  yields just that one element.
- `len()` stays at the original length after `next()` calls (3, 3, 3 …).

heapdex must implement the documented contract instead: `next_back` walks from the end,
`len()` counts what is left, `size_hint` exact.

## TryReserveError (`priority_queue::TryReserveError`)

`pub struct TryReserveError { /* private fields */ }` at the crate root. Returned by
`try_reserve` / `try_reserve_exact` on both queues.

| Impl | Notes |
|---|---|
| `Clone`, `Debug`, `PartialEq`, `Eq` | `PartialEq` is structural (rustdoc lists `StructuralPartialEq`, i.e. derived) |
| `Display` | `memory allocation failed because the computed capacity exceeded the collection's maximum` for a capacity overflow (both underlying sources) |
| `std::error::Error` | only with feature `std`; `source()` returns `None` (observed) |
| `From<alloc::collections::TryReserveError>` | conversion from the std/alloc error |
| `From<indexmap::TryReserveError>` | conversion from indexmap's error (indexmap 2.x) |

Debug output observed:

- from the queue's own failing `try_reserve(usize::MAX)`:
  `TryReserveError { kind: IndexMap(TryReserveError { kind: CapacityOverflow }) }`
- from `From<std::collections::TryReserveError>` (error of `Vec::<u8>::try_reserve(usize::MAX)`):
  `TryReserveError { kind: Std(TryReserveError { kind: CapacityOverflow }) }`

So it wraps one of two sources and the Display text forwards the wrapped error's text. For
heapdex: keep the type name, path and the two `From` impls (they are public API; the second
one forces a public dependency on `indexmap` 2.x unless heapdex is willing to drop it, which
would break any caller converting an indexmap error). Display text must match the wrapped
error's Display.
