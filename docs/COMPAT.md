# heapdex and priority-queue 2.7.0: compatibility

heapdex is an independent implementation, licensed MIT OR Apache-2.0, of the public
interface of the `priority-queue` crate at version 2.7.0 (licensed LGPL-3.0-or-later OR
MPL-2.0). It was written from a behavioural specification (`docs/spec/`) assembled from the
target's public documentation, issues and black-box runs, never from its source.

The pages under `docs/compat/` give every public item of the target exactly one row:

- **same** means a caller cannot tell the two apart: the same path, signature, impl-block
  bounds and documented behaviour. Undocumented behaviour that heapdex deliberately
  copies (iteration order, the serde element order) also counts as same.
- **differs** means a caller can observe a difference. Where the target's behaviour is a
  recorded defect, the row says what heapdex does instead; nothing the spec lists as a
  target defect is marked same.

Each row names the spec file or edge case (`E`-number, from `docs/spec/edge-cases.md` and
`edge-cases-2.md`) that pins the target's behaviour.

## Migrating

One line in `Cargo.toml`, with no change to the code:

```toml
priority-queue = { package = "heapdex", version = "=0.2.1" }
```

or depend on `heapdex` directly and alias it once: `use heapdex as priority_queue;`. The
paths and feature names (`std` default, `serde`, `benchmarks`) are the same, so imports keep
resolving. Code that implements or names `equivalent::Equivalent` also adds
`features = ["equivalent"]` (difference 13).

## How compatibility is proved

- **The target's own tests.** CI fetches `tests/priority_queue.rs` and
  `tests/double_priority_queue.rs` from the 2.7.0 tag, pinned by commit, and runs them
  unmodified against heapdex through a shim package whose library is named
  `priority_queue` and re-exports heapdex at the target's paths. They run with the feature
  `equivalent` and the real crate, and without it, where a package of that name re-exports
  heapdex's trait; each time under the target's four feature sets (none, `std`, `serde`, `std,serde`), in debug and release, and
  under Miri; the no_std build is checked for `thumbv6m-none-eabi`. See
  `docs/spec/test-suite.md`.
- **Differential property tests.** Random operation sequences run against heapdex and
  against priority-queue 2.7.0, used purely as a black-box oracle, and the results are
  compared: return values, lengths, lookups, iteration order, `into_vec`, serialized bytes,
  and pop sequences with ties removed. Rows marked differs are excluded from the comparison
  or compared by their stated rule (for example, `size_hint` must equal `len()`).

## Summary of differences

| # | Difference | priority-queue 2.7.0 | heapdex | Rows |
|---|---|---|---|---|
| 1 | Iterator `size_hint` | `(0, None)` from every iterator, contradicting `ExactSizeIterator` | `(n, Some(n))` for what remains; `ExtractIf` gives `(0, Some(unvisited))`, as an exact count is not knowable | [iterators](compat/iterators.md) |
| 2 | DPQ `IterMut` `next_back` and `len` | broken (issues #80, #81): `next_back` panics or returns the wrong element; `len` never drops | walks from the end; `len` counts what is left | [iterators](compat/iterators.md) |
| 3 | Deserializing a repeated item | panics | the last pair wins, as with `FromIterator` | [PQ traits](compat/pq-traits.md), [DPQ traits](compat/dpq-traits.md), [behaviours](compat/behaviours.md) |
| 4 | Debug entry order | the target's heap arrangement | heapdex's heap arrangement; same shape, same `Index(k)` keys | [PQ traits](compat/pq-traits.md), [DPQ traits](compat/dpq-traits.md), [behaviours](compat/behaviours.md) |
| 5 | Order among equal priorities | arbitrary, repeatable | arbitrary, repeatable, a different arbitrary order; unspecified in both | [behaviours](compat/behaviours.md) |
| 6 | Caught panics in user `Ord`/`Hash`/`Eq`/closures | can leave the queue inconsistent and later index out of bounds (issue #86) | memory-safe and internally consistent; heap order may be wrong | [behaviours](compat/behaviours.md) |
| 7 | `iter_mut` references outliving the iterator | open soundness issue #83 | fixed: no `Drop` repair; the order is rebuilt by the next operation that needs it, after the borrow has ended, so writes through such references are taken into account | [behaviours](compat/behaviours.md) |
| 8 | Exact `capacity()` numbers and the `reserve` overflow message | the target's own numbers and text | own numbers and text; every `>=` guarantee holds and overflow still panics; a queue holds at most 1,879,048,192 items | [PQ methods](compat/pq-methods.md), [DPQ methods](compat/dpq-methods.md) |
| 9 | `TryReserveError` Debug | names `IndexMap(…)` for the queue's own failures | same type, path, impls and Display text; Debug for heapdex's own failures may name a different wrapped source | [iterators](compat/iterators.md) |
| 10 | Heap structure | heap of indexes over an index map | 4-ary heap (PQ), min-max heap (DPQ); observable only through 4 and 5 | [behaviours](compat/behaviours.md) |
| 11 | Package name, version, licence | `priority-queue` 2.7.0, LGPL-3.0-or-later OR MPL-2.0 | `heapdex` 0.2, MIT OR Apache-2.0 | [crate](compat/crate.md) |
| 12 | `Drop` impls of `IterMut` and `ExtractIf` | rebuild the heap order when dropped | none: the order is rebuilt by the next operation on the queue that needs it (also after a leaked iterator or a caught panic); `peek`/`peek_min`/`peek_max` scan in O(n) until then | [iterators](compat/iterators.md) |
| 13 | Lookup trait | `equivalent::Equivalent` from the crate `equivalent` | `heapdex::Equivalent`, the same shape; with the feature `equivalent` it is that crate's trait | [crate](compat/crate.md) |
| 14 | `From<indexmap::TryReserveError>` | implemented | absent, so that indexmap is no dependency | [iterators](compat/iterators.md) |

The MSRV is not a difference: the target declares 1.65, and CI builds
heapdex with 1.65.

## Pages

| Page | Covers | Rows |
|---|---|---|
| [compat/crate.md](compat/crate.md) | package, MSRV, features, public dependencies, module paths, no_std | 41 |
| [compat/pq-methods.md](compat/pq-methods.md) | the 39 inherent methods of `PriorityQueue` | 39 |
| [compat/pq-traits.md](compat/pq-traits.md) | the 12 std and 2 serde impls of `PriorityQueue` | 14 |
| [compat/dpq-methods.md](compat/dpq-methods.md) | the 44 inherent methods of `DoublePriorityQueue` | 44 |
| [compat/dpq-traits.md](compat/dpq-traits.md) | the 12 std and 2 serde impls of `DoublePriorityQueue` | 14 |
| [compat/iterators.md](compat/iterators.md) | the 9 iterator types, each of their trait impls, `TryReserveError` and its impls | 46 |
| [compat/behaviours.md](compat/behaviours.md) | orders, Debug, serde, duplicates, equality, auto traits, panics, layout | 32 |

## Count

230 rows in total: 190 same, 40 differs.
