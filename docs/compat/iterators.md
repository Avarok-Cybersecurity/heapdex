# Iterator types and TryReserveError

Part of the [compatibility table](../COMPAT.md). Declarations, items, trait headers and
auto traits follow `docs/spec/06-iterators-and-errors.md`; heapdex keeps all of them.

The one change that touches every `Iterator` row: the target never overrides
`size_hint`, so every iterator probed reports `(0, None)`, which also contradicts the
`ExactSizeIterator` contract (both bounds must equal `len()`). heapdex reports `(n, Some(n))`
where `n` is what remains. `ExtractIf` cannot know how many of the remaining elements will
match, so its hint is `(0, Some(n))` with `n` the elements not yet visited: the tightest
hint that is still correct.

## Shared iterators (`core_iterators`)

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `Iter<'a, I: 'a, P: 'a>` | item `(&'a I, &'a P)`; from `iter()` and `&q`; `Send`/`Sync` iff `I: Sync, P: Sync`; no `Clone`/`Debug`/`Default` | identical declaration, item and auto traits | same | `06-iterators-and-errors.md` |
| `Iterator for Iter` | iteration order; `size_hint` `(0, None)` | same order; exact `size_hint` | differs | E39, E40 |
| `DoubleEndedIterator for Iter` | walks from the end, `rev()` is the exact reverse | identical | same | E33, E57 |
| `ExactSizeIterator for Iter` | `len()` exact, drops by one per item from either end | identical `len()` | same | now consistent with the hint (row above). E39, E40 |
| `FusedIterator for Iter` | implemented | implemented | same | `06-iterators-and-errors.md` |
| `IntoIter<I, P>` | item `(I, P)`; from `into_iter()`; `Send` iff `I, P: Send`, `Sync` iff `I, P: Sync` | identical | same | `06-iterators-and-errors.md` |
| `Iterator for IntoIter` | iteration order; `size_hint` `(0, None)` | same order; exact `size_hint` | differs | E34, E41 |
| `DoubleEndedIterator for IntoIter` | exact reverse | identical | same | `06-iterators-and-errors.md` |
| `ExactSizeIterator for IntoIter` | `len()` exact | identical | same | E41 |
| `FusedIterator for IntoIter` | implemented | implemented | same | `06-iterators-and-errors.md` |
| `Drain<'a, I: 'a, P: 'a>` | item `(I, P)`; from `drain()`; queue empty once dropped; auto traits as `IntoIter` | identical | same | E47 |
| `Iterator for Drain` | iteration order; `size_hint` `(0, None)` | same order; exact `size_hint` | differs | E41, E47 |
| `DoubleEndedIterator for Drain` | exact reverse | identical | same | E48 |
| `ExactSizeIterator for Drain` | `len()` exact | identical | same | E41, E47 |
| `FusedIterator for Drain` | implemented | implemented | same | `06-iterators-and-errors.md` |

## PriorityQueue iterators (`priority_queue::iterators`)

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `IterMut<'a, I: 'a, P, H: 'a = RandomState> where P: Ord + 'a` | item `(&'a mut I, &'a mut P)`; only `Iterator` + `Drop`; `!UnwindSafe` | same declaration and auto traits; no `Drop` impl (see the `Drop` row) | differs | `06-iterators-and-errors.md` |
| `Iterator for IterMut` | iteration order; `size_hint` `(0, None)` | same order; exact `size_hint` | differs | E44, E45 |
| `Drop for IterMut` | rebuilds heap order, exhausted or not | no `Drop` impl: heapdex restores the order lazily, in the next operation on the queue that needs it, so priorities written through references that outlive the iterator are also taken into account | differs | E45, E46 |
| `IntoSortedIter<I, P, H = RandomState>` | item `(I, P)`; only `Iterator` | identical | same | no `len()` in either crate. E42 |
| `Iterator for IntoSortedIter` | highest first; `None` again after exhaustion; `size_hint` `(0, None)` | same order and repeated `None`; exact `size_hint` | differs | order among equal priorities: tie. E27, E42, E43 |
| `ExtractIf<'a, I: 'a, P, F, H: 'a = RandomState> where P: Ord + 'a` | item `(I, P)`; only `Iterator` + `Drop`; `!UnwindSafe` | same declaration and auto traits; no `Drop` impl (see the `Drop` row) | differs | `06-iterators-and-errors.md` |
| `Iterator for ExtractIf` | yields and removes matches in iteration order; `size_hint` `(0, None)` | identical yield order; `size_hint` `(0, Some(unvisited))` | differs | E61, E62, E63 |
| `Drop for ExtractIf` | rebuilds heap order; unvisited elements stay, untested | no `Drop` impl: heapdex restores the order lazily, in the next operation on the queue that needs it, so priorities written through references that outlive the iterator are also taken into account | differs | E61 |

## DoublePriorityQueue iterators (`double_priority_queue::iterators`)

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `IterMut<'a, I: 'a, P, H: 'a = RandomState> where P: Ord + 'a` | item `(&'a mut I, &'a mut P)`; `Iterator`, `DoubleEndedIterator`, `ExactSizeIterator`, `FusedIterator`, `Drop` | same declaration and auto traits; no `Drop` impl (see the `Drop` row) | differs | `06-iterators-and-errors.md` |
| `Iterator for IterMut` | iteration order; `size_hint` `(0, None)` | same order; exact `size_hint` | differs | E51, E56 |
| `DoubleEndedIterator for IterMut` | defect #80: first `next_back` panics (debug, subtract overflow) or returns the first element (release); `rev()` yields one element | walks from the end; `rev()` is the exact reverse | differs | E54, E55 |
| `ExactSizeIterator for IterMut` | defect #81: `len()` never decreases | `len()` counts what is left | differs | E51, E52, E53 |
| `FusedIterator for IterMut` | implemented | implemented | same | `06-iterators-and-errors.md` |
| `Drop for IterMut` | rebuilds heap order | no `Drop` impl: heapdex restores the order lazily, in the next operation on the queue that needs it, so priorities written through references that outlive the iterator are also taken into account | differs | E56 |
| `IntoSortedIter<I, P, H = RandomState> where P: Ord` | item `(I, P)`; `Iterator`, `DoubleEndedIterator`, `ExactSizeIterator`, `FusedIterator` | identical | same | `06-iterators-and-errors.md` |
| `Iterator for IntoSortedIter` | `next` pops the min; `size_hint` `(0, None)` | same order; exact `size_hint` | differs | E49, E58 |
| `DoubleEndedIterator for IntoSortedIter` | `next_back` pops the max; interleaves with `next` | identical | same | E49, E50 |
| `ExactSizeIterator for IntoSortedIter` | `len()` exact | identical | same | E49, E58 |
| `FusedIterator for IntoSortedIter` | implemented | implemented | same | E49 |
| `ExtractIf<'a, I: 'a, P, F, H: 'a = RandomState> where P: Ord + 'a` | as the PQ `ExtractIf` | identical | same | `06-iterators-and-errors.md` |
| `Iterator for ExtractIf` | yields and removes matches; `size_hint` not recorded by the spec | `size_hint` `(0, Some(unvisited))` | differs | the PQ twin reports `(0, None)`. `06-iterators-and-errors.md` |
| `Drop for ExtractIf` | rebuilds heap order | no `Drop` impl: heapdex restores the order lazily, in the next operation on the queue that needs it, so priorities written through references that outlive the iterator are also taken into account | differs | `06-iterators-and-errors.md` |

## TryReserveError

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `TryReserveError` | opaque struct at the crate root, returned by `try_reserve` and `try_reserve_exact` | identical name, path and opacity | same | `06-iterators-and-errors.md` |
| `Clone` | derived | implemented | same | E140 |
| `Debug` | `TryReserveError { kind: IndexMap(TryReserveError { kind: CapacityOverflow }) }` for the queue's own failures; `kind: Std(…)` when converted from the alloc error | same outer shape; for heapdex's own failures the wrapped source it names may differ | differs | the target documents no Debug text; it was recorded black-box. E108, E113 |
| `PartialEq` | structural | structural | same | `06-iterators-and-errors.md` |
| `Eq` | implemented | implemented | same | E140 |
| `Display` | the wrapped error's text, e.g. `memory allocation failed because the computed capacity exceeded the collection's maximum` | the same text | same | E109, E110, E113 |
| `std::error::Error` | only with `std`; `source()` returns `None` | identical | same | E113, E139 |
| `From<alloc::collections::TryReserveError>` | implemented, also without `std` | implemented | same | E113, E140 |
| `From<indexmap::TryReserveError>` | implemented (indexmap 2.x) | implemented (indexmap 2.x) | same | keeping it keeps indexmap a public dependency. `06-iterators-and-errors.md` |
