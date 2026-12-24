# priority-queue 2.7.0: interface contract, overview

Clean-room spec written by the spec author from public material only: the crates.io
registry metadata, the README at tag `2.7.0`, the rendered rustdoc item pages (signatures,
trait-impl lists, doc prose), GitHub issues, and black-box runs of the installed crate. No
implementation source was opened. All prose here is my own wording. See `SOURCES.md`.

Files in this directory:

| File | Contents |
|---|---|
| `00-overview.md` | crate facts, features, dependencies, module map, re-exports |
| `01-pq-construct-and-query.md` | `PriorityQueue`: constructors, capacity, read-only methods |
| `02-pq-mutation.md` | `PriorityQueue`: push family, change, remove, pop, retain, extract |
| `03-pq-traits.md` | `PriorityQueue`: every trait impl, Debug and serde formats |
| `04-dpq-api.md` | `DoublePriorityQueue`: methods |
| `05-dpq-traits.md` | `DoublePriorityQueue`: trait impls |
| `06-iterators-and-errors.md` | all iterator types and `TryReserveError` |
| `removal-order.md` | iteration order after append, retain, retain_mut, extract_if |
| `edge-cases.md`, `edge-cases-2.md` | 143 recorded operation sequences and their outputs |
| `performance-claims.md` | documented complexities, published benchmarks, my timing probe |
| `keyed-priority-queue.md` | bench comparator: licence and the API used |
| `test-suite.md` | the target's test files, features, import paths, how they run |
| `SOURCES.md` | every URL, version and lab command used |

## Crate facts

- Package name `priority-queue`, library crate name `priority_queue`. Version 2.7.0,
  published 2025-09-27 (sparse index `pubtime` 2025-09-27T17:19:40Z).
- Licence field: `LGPL-3.0-or-later OR MPL-2.0`.
- `rust-version = "1.65.0"` (MSRV). Edition 2021.
- Registry description: a priority queue implemented as a heap with an efficient
  change-priority operation. Keywords priority, queue, heap; categories data-structures,
  algorithms.
- Git tag `2.7.0` = commit `0c76fb8fe75e4457f16f8e6c8e86508d1a89ba1d`.
- docs.rs builds with `features = ["serde"]` and `--cfg docsrs`.

## Purpose (what the crate offers, in brief)

Two keyed priority queues. Each element is a pair (item `I`, priority `P`). Items are unique
(identified by `Hash + Eq`), so the queue doubles as a map from item to priority. Besides
push/peek/pop it supports looking up, changing and removing an element *by item* in
logarithmic time.

- `PriorityQueue<I, P, H>`: max-queue (greatest `P` comes out first). Use
  `std::cmp::Reverse` for a min-queue.
- `DoublePriorityQueue<I, P, H>`: both ends; peek/pop the minimum and the maximum.

Bounds used throughout: `I: Hash + Eq`, `P: Ord`, `H: BuildHasher`. The public docs say the
items live in an `IndexMap` with the heap kept as a heap of indexes; that is only background,
nothing in the public API exposes `IndexMap` types except `TryReserveError` conversions.

## Cargo features

| Feature | Default | Enables |
|---|---|---|
| `std` | yes | `indexmap/std` and `serde?/std`. Makes the hasher type parameter default to `std::hash::RandomState` (`H = RandomState`), adds `new()` and `with_capacity()`, and adds `impl std::error::Error for TryReserveError`. |
| `serde` | no | implicit feature from the optional `serde` dependency (`serde = { version = "1", default-features = false, features = ["alloc"] }`). Adds `Serialize` and `Deserialize<'de>` for both queue types. Works with and without `std` (that is the 2.7.0 change). |
| `benchmarks` | no | no dependencies. Enabling it changes nothing in the rendered public API (I diffed the rendered docs with and without it). It only matters to the upstream bench file. |

The crate is `no_std` + `alloc` when `std` is off. Verified black-box with
`default-features = false`:

- `PriorityQueue<u32, u32>` (two type arguments) does **not** compile: the third parameter
  has no default without `std`. Same for `DoublePriorityQueue` and for the iterator types
  that carry `H` (`IterMut`, `ExtractIf`, `IntoSortedIter`).
- `new()` and `with_capacity()` do not exist without `std`.
- `with_default_hasher()`, `with_capacity_and_default_hasher()`, `with_hasher()`,
  `with_capacity_and_hasher()` exist without `std`.
- `From<Vec<(I, P)>>`, `FromIterator`, serde impls exist without `std`.
- `TryReserveError` keeps `Clone, Debug, Display, PartialEq, Eq` and
  `From<alloc::collections::TryReserveError>` without `std`; it loses `Error`.

## Dependencies that show in the public API

| Crate | Requirement | Visible as |
|---|---|---|
| `equivalent` | `^1.0.1` | every lookup method is generic over `Q: ?Sized + Equivalent<I> + Hash` where `Equivalent` is `equivalent::Equivalent` (the same trait that `indexmap` re-exports as `indexmap::Equivalent`). The crate does **not** re-export it. Tests import `equivalent::Equivalent` directly. The blanket impl (`Q: Eq`, `K: Borrow<Q>`) gives the familiar `Borrow`-style lookups (`String` item looked up by `&str`). |
| `indexmap` | `^2.2`, `default-features = false` | `impl From<indexmap::TryReserveError> for TryReserveError`. Nothing else. |
| `serde` | `^1`, optional | `Serialize`, `Deserialize` impls. |
| `core::hash::BuildHasher` | std | the `H` parameter. Default `std::hash::RandomState` (rendered as `std::hash::random::RandomState`) under `std`. |

No other runtime dependency. Dev-dependencies (tests/benches only): `serde_test 1`,
`serde 1` with `derive`, `serde_json 1`, `uuid 1` (`v4`, `serde`), `hashbrown 0.14`,
`twox-hash 1.5` (`default-features = false`).

## Public module map

Every public item and every path it can be named by:

| Item | Paths |
|---|---|
| `PriorityQueue<I, P, H = RandomState>` | `priority_queue::PriorityQueue` (re-export), `priority_queue::priority_queue::PriorityQueue` |
| `DoublePriorityQueue<I, P, H = RandomState>` | `priority_queue::DoublePriorityQueue` (re-export), `priority_queue::double_priority_queue::DoublePriorityQueue` |
| `TryReserveError` | `priority_queue::TryReserveError` |
| `Iter<'a, I, P>` | `priority_queue::core_iterators::Iter` |
| `IntoIter<I, P>` | `priority_queue::core_iterators::IntoIter` |
| `Drain<'a, I, P>` | `priority_queue::core_iterators::Drain` |
| PQ `IterMut<'a, I, P, H = RandomState>` | `priority_queue::priority_queue::iterators::IterMut` |
| PQ `IntoSortedIter<I, P, H = RandomState>` | `priority_queue::priority_queue::iterators::IntoSortedIter` |
| PQ `ExtractIf<'a, I, P, F, H = RandomState>` | `priority_queue::priority_queue::iterators::ExtractIf` |
| DPQ `IterMut<'a, I, P, H = RandomState>` | `priority_queue::double_priority_queue::iterators::IterMut` |
| DPQ `IntoSortedIter<I, P, H = RandomState>` | `priority_queue::double_priority_queue::iterators::IntoSortedIter` |
| DPQ `ExtractIf<'a, I, P, F, H = RandomState>` | `priority_queue::double_priority_queue::iterators::ExtractIf` |

Modules: `core_iterators` (shared by both queues), `priority_queue` (contains the struct and a
submodule `iterators`), `double_priority_queue` (same shape). The crate root re-exports exactly
two items: `pub use crate::double_priority_queue::DoublePriorityQueue;` and
`pub use crate::priority_queue::PriorityQueue;`. `TryReserveError` is defined at the root.
There are no free functions, traits, macros or constants.

Struct declarations (fields are private and unnamed in the API):

- `pub struct PriorityQueue<I, P, H = RandomState>` (no where clause)
- `pub struct DoublePriorityQueue<I, P, H = RandomState>` (no where clause)
- `pub struct TryReserveError` (opaque)

## Crate-level guarantees and warnings (paraphrased)

- Items must satisfy `k1 == k2 ⇒ hash(k1) == hash(k2)`.
- Changing an item through a `&mut I` in a way that alters `Hash`/`Eq` is a logic error
  (not UB). Changing priorities through `&mut P` handed out by `iter_mut`, `retain_mut`,
  `extract_if`, `pop_if` is allowed; the heap is repaired afterwards.
- Ties between equal priorities: maintainer (issues #29, #61) says the order is arbitrary but
  deterministic for the same sequence of operations, independent of the hasher, not stable
  (FIFO is not promised). heapdex need not reproduce the target's tie order; see
  `edge-cases.md` for what the target does.

## Known defects in 2.7.0 (from black-box runs and issues; do not copy)

1. DPQ `IterMut::next_back` is broken: debug builds panic "attempt to subtract with
   overflow", release builds yield a wrong, short sequence. Issue #80, fixed upstream after
   2.7.0.
2. DPQ `IterMut::len()` never decreases while iterating (issue #81, fixed after 2.7.0).
3. Every iterator I probed (all except DPQ `ExtractIf`), including the `ExactSizeIterator`
   ones, returns `size_hint() == (0, None)`, which breaks the `ExactSizeIterator` contract
   (`len` must equal both bounds). heapdex should report exact hints.
4. Deserializing input that contains the same item twice **panics** (unwrap on `None`) for
   both queue types.
5. Issue #86 (open): if a user `Ord::cmp` panics in the middle of a push and the panic is
   caught, the queue can be left inconsistent and later index out of bounds. heapdex must
   stay memory-safe and consistent under panicking `Ord`/`Hash`/`Eq`/closures.
6. Issue #83 (open, soundness): references taken from `iter_mut` live as long as the queue
   borrow, so they outlive the iterator, whose drop repairs the heap. A priority written
   through such a reference after the drop is not re-heapified. heapdex keeps the signature
   but must stay memory-safe in that case; at worst it may be a logic error.
