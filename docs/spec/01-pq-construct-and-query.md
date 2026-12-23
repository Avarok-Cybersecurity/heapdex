# PriorityQueue<I, P, H>: constructors, capacity, queries

`pub struct PriorityQueue<I, P, H = RandomState>` (default only under feature `std`).
A max-priority queue of unique items. Every method below is inherent (`impl` on the struct).

The **impl-block bounds matter** for drop-in compatibility: some methods are callable with
no bounds at all (e.g. `len` on a queue whose `P` is not `Ord`). The target groups its
methods into these impl blocks; each method below names its block.

| Block | Bounds |
|---|---|
| B-std | `impl<I, P> PriorityQueue<I, P>` where `P: Ord, I: Hash + Eq` (only with `std`; `H` is `RandomState`) |
| B-defh | `impl<I, P, H> PriorityQueue<I, P, H>` where `P: Ord, I: Hash + Eq, H: BuildHasher + Default` |
| B-h | `impl<I, P, H> PriorityQueue<I, P, H>` where `P: Ord, I: Hash + Eq, H: BuildHasher` |
| B-none | `impl<I, P, H> PriorityQueue<I, P, H>` (no bounds) |
| B-ord | `impl<I, P, H> PriorityQueue<I, P, H>` where `P: Ord` |
| B-full | `impl<I, P, H> PriorityQueue<I, P, H>` where `P: Ord, I: Hash + Eq, H: BuildHasher` (second block with the same bounds as B-h; holds the mutating methods in `02-pq-mutation.md`) |

`Hash`, `Eq`, `Ord`, `BuildHasher` are the `core` traits.

## Constructors

| Signature | Block | Behaviour |
|---|---|---|
| `pub fn new() -> Self` | B-std | empty queue, `RandomState` hasher; `capacity() == 0` observed |
| `pub fn with_capacity(capacity: usize) -> Self` | B-std | empty, room for at least `capacity` elements without reallocating; `with_capacity(0)` allocates nothing (`capacity() == 0`); `with_capacity(10).capacity() == 10` observed |
| `pub fn with_default_hasher() -> Self` | B-defh | empty, hasher `H::default()` |
| `pub fn with_capacity_and_default_hasher(capacity: usize) -> Self` | B-defh | as `with_capacity` with `H::default()` |
| `pub const fn with_hasher(hash_builder: H) -> Self` | B-h | empty, given hasher. **`const fn`** (since 2.6.0); must be usable in a `const`/`static` initialiser |
| `pub fn with_capacity_and_hasher(capacity: usize, hash_builder: H) -> Self` | B-h | room for at least `capacity`; capacity 0 means no allocation |

`Default::default()` (see `03-pq-traits.md`) needs `I: Hash + Eq, P: Ord, H: BuildHasher +
Default` and gives an empty queue.

Note: `with_hasher` is a `const fn` on an impl with the bound `H: BuildHasher`; that is
allowed from Rust 1.61, so it fits the 1.65 MSRV. It must not call trait methods.

## Capacity management

| Signature | Block | Behaviour |
|---|---|---|
| `pub fn capacity(&self) -> usize` | B-none | how many elements fit without reallocation; a lower bound |
| `pub fn shrink_to_fit(&mut self)` | B-none | shrink internal storage as far as possible. Observed: len 2, after `reserve(100)` capacity 112, after `shrink_to_fit` capacity 2 |
| `pub fn reserve(&mut self, additional: usize)` | B-none | afterwards `capacity() >= len() + additional`; may over-allocate; no-op if already enough. **Panics** if the new capacity overflows `usize` (observed `reserve(usize::MAX)` panics with message `Hash table capacity overflow`, which comes from the underlying hash table; heapdex only needs to panic) |
| `pub fn reserve_exact(&mut self, additional: usize)` | B-none | like `reserve` without deliberate over-allocation (allocator may still give more). Docs claim O(n). Observed: len 2, cap 2, `reserve_exact(5)` → capacity 7 |
| `pub fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError>` | B-none | fallible `reserve`; returns `Err` instead of panicking/aborting. Docs claim O(n). `try_reserve(10)` → `Ok(())`; `try_reserve(usize::MAX)` → `Err` |
| `pub fn try_reserve_exact(&mut self, additional: usize) -> Result<(), TryReserveError>` | B-none | fallible `reserve_exact`. `try_reserve_exact(usize::MAX / 2)` → `Err` |

Error value observed for both failing calls above: Debug
`TryReserveError { kind: IndexMap(TryReserveError { kind: CapacityOverflow }) }`,
Display `memory allocation failed because the computed capacity exceeded the collection's
maximum`. See `06-iterators-and-errors.md` for what heapdex must match.

## Size

| Signature | Block | Behaviour |
|---|---|---|
| `pub fn len(&self) -> usize` | B-none | number of elements |
| `pub fn is_empty(&self) -> bool` | B-none | `len() == 0` |

## Read-only access

| Signature | Block | Returns |
|---|---|---|
| `pub fn peek(&self) -> Option<(&I, &P)>` | B-none | the pair with the greatest priority, `None` if empty. Docs: O(1). Note: callable without `P: Ord` |
| `pub fn iter(&self) -> Iter<'_, I, P>` | B-none | `core_iterators::Iter`, yields `(&I, &P)`, order documented as arbitrary (observed order: see below) |
| `pub fn get_priority<Q>(&self, item: &Q) -> Option<&P>` where `Q: ?Sized + Equivalent<I> + Hash` | B-h | priority of the item, `None` if absent |
| `pub fn contains<Q>(&self, item: &Q) -> bool` where `Q: ?Sized + Equivalent<I> + Hash` | B-h | whether the item is present (since 2.5.0) |
| `pub fn get<Q>(&self, item: &Q) -> Option<(&I, &P)>` where `Q: ?Sized + Equivalent<I> + Hash` | B-h | the stored item (not the probe) and its priority |

The `get*`/`contains` family sits in the B-full block in the target (bounds
`P: Ord, I: Hash + Eq, H: BuildHasher`); B-h and B-full have identical bounds, so the
distinction is invisible to callers.

## Mutable access without changing priority

| Signature | Block | Behaviour |
|---|---|---|
| `pub fn peek_mut(&mut self) -> Option<(&mut I, &P)>` | B-full | max pair with a mutable item and a shared priority; O(1). Mutating the item's `Hash`/`Eq` is a logic error. The priority cannot be changed this way (no guard type: plain references) |
| `pub fn get_mut<Q>(&mut self, item: &Q) -> Option<(&mut I, &P)>` where `Q: ?Sized + Equivalent<I> + Hash` | B-full | as above for an arbitrary item; `None` if absent |

## Iteration order that callers can observe (not documented, recorded black-box)

The docs say `iter`, `iter_mut`, `into_iter`, `drain`, `into_vec`, `retain` visit elements
in arbitrary order. What 2.7.0 actually does, consistently across runs:

- Order is **insertion order** of distinct items (a duplicate push keeps the original slot).
- Removing an element by `remove`, `pop`, `pop_if` or `extract_if` moves the element that
  was **last** in that order into the removed element's slot. `retain`/`retain_mut` instead
  keep survivors in their relative order. `append` has its own rule. See `removal-order.md`.
  Example: order `[a, b, c, d, e]`, remove `b` → `[a, e, c, d]`; then pop `e` →
  `[a, d, c]`.
- `change_priority` does not change the order.
- `Iter`, `IntoIter`, `Drain` are double-ended; reversing gives the exact reverse.
- serde serialization writes elements in this same order.

heapdex is free to keep any order the docs allow, but matching this one makes the
serialized form and `into_vec` byte-identical with the target, which differential tests
will appreciate. Recommended: match it.
