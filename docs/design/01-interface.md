# 01 Interface

## What is matched

The whole public surface of `priority-queue` 2.7.0 as recorded in [../spec/](../spec/):
the two queue types with their 39 and 44 inherent methods, the impl-block bounds of every
method (so code that compiles against the target compiles against heapdex), the 12 std
trait impls and 2 serde impls of each type, the nine iterator types with their trait impls,
`TryReserveError`, the module paths, the default hasher (`std::hash::RandomState` with the
`std` feature, none without it) and the feature names `std`, `serde` and `benchmarks`.

Lookups use `heapdex::Equivalent`, which has the shape of the trait in the `equivalent` crate. With
the feature `equivalent` it is that trait, so a probe type written for the target works unchanged.
`From<indexmap::TryReserveError>` is the one item left out: it would bring indexmap along.

## Migration

One line in `Cargo.toml`, no code change:

```toml
priority-queue = { package = "heapdex", version = "=0.2.0" }
```

Code that names the crate directly can write `use heapdex as priority_queue;` instead.

## Observable behaviour kept on purpose

- Iteration order is insertion order, and removing an element moves the last element into
  its slot. `iter`, `into_iter`, `drain`, `into_vec`, `retain` visits and serde output all
  follow it, so serialized queues are byte-identical with the target's.
- `push` and `extend` on a present item keep the stored item and take the new priority;
  `FromIterator` keeps the last duplicate pair; `From<Vec>` keeps the first; `append` keeps
  the copies of the longer queue (ties: `self`).
- Equality ignores order and hasher type.
- serde: a sequence of `(item, priority)` tuples; the visitor expects `A priority queue`.

## Deliberate differences

| # | Difference | Why |
|---|---|---|
| 1 | every iterator reports an exact `size_hint` | the target returns `(0, None)`, breaking `ExactSizeIterator` |
| 2 | DPQ `IterMut::next_back` and `len` work | target defects #80, #81 |
| 3 | deserializing a duplicate item: the last pair wins | the target panics |
| 4 | `Debug` has the target's shape but heapdex's heap order | the order is the heap layout |
| 5 | order among equal priorities | unspecified in both |
| 6 | a panicking `Ord`/`Hash`/`Eq`/closure leaves the queue consistent | target issue #86 |
| 7 | exact `capacity()` values | only the `>=` guarantees are contract |
| 8 | `TryReserveError`'s Debug may name another wrapped source | Display is the same |

Each row has a named test (see [04-proof.md](04-proof.md)) and a row in
[../COMPAT.md](../COMPAT.md).
