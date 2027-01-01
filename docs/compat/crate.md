# Crate layout, features, MSRV and no_std

Part of the [compatibility table](../COMPAT.md). Columns: what priority-queue 2.7.0 offers,
what heapdex offers, whether the two are the same, and the spec file or edge case
(`E`-number) that records the target's behaviour. Spec files live in `docs/spec/`.

## Package

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| Package and library name | package `priority-queue`, library `priority_queue` | package `heapdex`, library `heapdex` | differs | rename it back in Cargo.toml: `priority-queue = { package = "heapdex", version = "=0.2.0" }`, or `use heapdex as priority_queue;`. `00-overview.md` |
| Version | 2.7.0 | 0.2.x | differs | the 0.2 line is the one that tracks the 2.7.0 surface. `00-overview.md` |
| Licence | `LGPL-3.0-or-later OR MPL-2.0` | `MIT OR Apache-2.0` | differs | heapdex is an independent implementation written from a behavioural spec. `00-overview.md` |
| MSRV (`rust-version`) | 1.65.0 | 1.65, built in CI | same | `with_hasher` as a `const fn` with a `BuildHasher` bound needs 1.61, so 1.65 is reachable. `00-overview.md`, `01-pq-construct-and-query.md` |

## Cargo features

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `std` (default) | on by default; gives `H = RandomState`, `new`, `with_capacity`, `impl Error for TryReserveError` | same name, on by default, enables the same four things | same | `00-overview.md` |
| `serde` | optional; `Serialize` + `Deserialize` for both queues, with or without `std` | same name and reach, serde 1.x with `alloc` only | same | wire form in [behaviours](behaviours.md). `00-overview.md`, E141 |
| `equivalent` | none: the crate is always there | optional; makes `heapdex::Equivalent` that crate's trait | differs | see the lookup bound below |
| `benchmarks` | accepted, changes nothing in the public API | accepted, no effect | same | kept so feature lists written for the target still resolve. `00-overview.md` |
| Default hasher | `std::hash::RandomState` under `std`; none without it | `std::hash::RandomState` under `std`; none without it | same | `00-overview.md` |

## Public dependencies

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| Lookup bound `Q: ?Sized + Equivalent<I> + Hash` | `equivalent::Equivalent` from crate `equivalent` 1.x, not re-exported | `heapdex::Equivalent`, of the same shape; with the feature `equivalent` it is that crate's trait, re-exported | differs | a probe type written for the target (including one going through `indexmap::Equivalent`) works unchanged with the feature. Borrowed forms need neither. `00-overview.md`, `test-suite.md`, E98, E99 |
| `indexmap` in the public API | only through `From<indexmap::TryReserveError> for TryReserveError` | none: `indexmap` is no dependency | differs | see [iterators and errors](iterators.md). `06-iterators-and-errors.md` |
| `serde` | 1.x, optional, no default features, `alloc` | 1.x, optional, no default features, `alloc` | same | `00-overview.md` |

## Module paths

Every path the target exposes, spelled with the heapdex crate name.

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| Module `core_iterators` | `priority_queue::core_iterators` | `heapdex::core_iterators` | same | shared by both queues. `00-overview.md` |
| Module `priority_queue` | `priority_queue::priority_queue` | `heapdex::priority_queue` | same | `00-overview.md` |
| Module `priority_queue::iterators` | `priority_queue::priority_queue::iterators` | `heapdex::priority_queue::iterators` | same | `00-overview.md` |
| Module `double_priority_queue` | `priority_queue::double_priority_queue` | `heapdex::double_priority_queue` | same | `00-overview.md` |
| Module `double_priority_queue::iterators` | `priority_queue::double_priority_queue::iterators` | `heapdex::double_priority_queue::iterators` | same | `00-overview.md` |
| `PriorityQueue<I, P, H = RandomState>` at the root | re-export `priority_queue::PriorityQueue` | `heapdex::PriorityQueue` | same | default `H` only with `std`. `00-overview.md`, E136 |
| `PriorityQueue` in its module | `priority_queue::priority_queue::PriorityQueue` | `heapdex::priority_queue::PriorityQueue` | same | `00-overview.md` |
| `DoublePriorityQueue<I, P, H = RandomState>` at the root | re-export `priority_queue::DoublePriorityQueue` | `heapdex::DoublePriorityQueue` | same | `00-overview.md` |
| `DoublePriorityQueue` in its module | `priority_queue::double_priority_queue::DoublePriorityQueue` | `heapdex::double_priority_queue::DoublePriorityQueue` | same | `00-overview.md` |
| `TryReserveError` | defined at the root, `priority_queue::TryReserveError` | `heapdex::TryReserveError` | same | `06-iterators-and-errors.md` |
| `Iter<'a, I, P>` | `priority_queue::core_iterators::Iter` | `heapdex::core_iterators::Iter` | same | `06-iterators-and-errors.md` |
| `IntoIter<I, P>` | `priority_queue::core_iterators::IntoIter` | `heapdex::core_iterators::IntoIter` | same | `06-iterators-and-errors.md` |
| `Drain<'a, I, P>` | `priority_queue::core_iterators::Drain` | `heapdex::core_iterators::Drain` | same | `06-iterators-and-errors.md` |
| PQ `IterMut` | `priority_queue::priority_queue::iterators::IterMut` | `heapdex::priority_queue::iterators::IterMut` | same | `06-iterators-and-errors.md` |
| PQ `IntoSortedIter` | `priority_queue::priority_queue::iterators::IntoSortedIter` | `heapdex::priority_queue::iterators::IntoSortedIter` | same | `06-iterators-and-errors.md` |
| PQ `ExtractIf` | `priority_queue::priority_queue::iterators::ExtractIf` | `heapdex::priority_queue::iterators::ExtractIf` | same | `06-iterators-and-errors.md` |
| DPQ `IterMut` | `priority_queue::double_priority_queue::iterators::IterMut` | `heapdex::double_priority_queue::iterators::IterMut` | same | `06-iterators-and-errors.md` |
| DPQ `IntoSortedIter` | `priority_queue::double_priority_queue::iterators::IntoSortedIter` | `heapdex::double_priority_queue::iterators::IntoSortedIter` | same | `06-iterators-and-errors.md` |
| DPQ `ExtractIf` | `priority_queue::double_priority_queue::iterators::ExtractIf` | `heapdex::double_priority_queue::iterators::ExtractIf` | same | `06-iterators-and-errors.md` |
| Other root items | none: no free functions, traits, macros or constants | none at the target's paths | same | `00-overview.md` |

## Without `std` (`default-features = false`)

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `no_std` + `alloc` build | builds, including for `thumbv6m-none-eabi` | builds the same way | same | `00-overview.md`, `test-suite.md` |
| Two-argument `PriorityQueue<u32, u32>` | compile error E0107 (no default `H`) | the same error | same | E136 |
| `new()` / `with_capacity()` | not defined (E0599) | not defined | same | E137 |
| Constructors taking a hasher | `with_default_hasher`, `with_capacity_and_default_hasher`, `with_hasher`, `with_capacity_and_hasher` all present | all present | same | E138 |
| `TryReserveError: Error` | not implemented (E0277) | not implemented | same | E139 |
| Other `TryReserveError` impls | `Clone`, `Debug`, `Display`, `PartialEq`, `Eq`, `From<alloc::collections::TryReserveError>` kept | all kept | same | E140 |
| serde without `std` | `Serialize + DeserializeOwned` compile | compile | same | E141 |
| `From<Vec>` and `collect()` with a custom hasher | compile | compile | same | E142 |
| Iterator types that carry `H` | `IterMut`, `IntoSortedIter`, `ExtractIf` need all arguments (E0107) | the same | same | E143 |
