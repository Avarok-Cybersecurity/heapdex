# keyed_priority_queue (bench comparator only)

Interface record for benchmarking. Nothing here comes from its source; implementers must
not read its source either (treat as off-limits regardless of licence).

## Identity and licence

- Crate `keyed_priority_queue`, latest version **0.4.2** (sparse index; published
  2023-11-15T19:56:37Z; checksum `4ee7893dab2e44ae5f9d0173f26ff4aa327c10b01b06a72b52dd9405b628640d`).
  Versions on the index: …, 0.4.0, 0.4.1, 0.4.2.
- Registry licence field: **`MIT`** (crates.io API `versions/0.4.2` and the packaged
  manifest agree).
- Licence file in the repository (github.com/AngelicosPhosphoros/keyed_priority_queue):
  `LICENSE.md` (name only; contents not read). The published `.crate` contains no licence
  file (only `Cargo.toml`, `Readme.md` among top-level metadata files).
- `rust-version = "1.63"`, edition 2021. Only runtime dependency: `indexmap ^2.1.0`
  (default features). No cargo features.
- Max-queue: `pop` returns the greatest priority.

## API used by the benchmark

`pub struct KeyedPriorityQueue<TKey, TPriority, S = RandomState> where TKey: Hash + Eq,
TPriority: Ord, S: BuildHasher` (note: the bounds sit on the struct itself, unlike
priority-queue).

Constructors — `impl<TKey: Hash + Eq, TPriority: Ord> KeyedPriorityQueue<TKey, TPriority, RandomState>`:

- `pub fn new() -> Self`
- `pub fn with_capacity(capacity: usize) -> Self`

Everything else — `impl<TKey: Hash + Eq, TPriority: Ord, S: BuildHasher> KeyedPriorityQueue<TKey, TPriority, S>`:

| Signature | Doc claim |
|---|---|
| `pub fn with_hasher(hasher: S) -> Self` | |
| `pub fn with_capacity_and_hasher(capacity: usize, hasher: S) -> Self` | |
| `pub fn reserve(&mut self, additional: usize)` | panics on `usize` overflow |
| `pub fn push(&mut self, key: TKey, priority: TPriority) -> Option<TPriority>` | average O(log n); existing key → priority replaced, old returned |
| `pub fn pop(&mut self) -> Option<(TKey, TPriority)>` | O(log n) |
| `pub fn peek(&self) -> Option<(&TKey, &TPriority)>` | O(1) |
| `pub fn entry(&mut self, key: TKey) -> Entry<'_, TKey, TPriority, S>` | amortised O(1) |
| `pub fn get_priority<Q>(&self, key: &Q) -> Option<&TPriority> where TKey: Borrow<Q>, Q: Hash + Eq + ?Sized` | O(1) average |
| `pub fn set_priority<Q>(&mut self, key: &Q, priority: TPriority) -> Result<TPriority, SetPriorityNotFoundError> where TKey: Borrow<Q>, Q: Hash + Eq + ?Sized` | O(1) best, O(log n) average; `Err` if key absent; `Ok(old)` |
| `pub fn remove<Q>(&mut self, key: &Q) -> Option<TPriority> where TKey: Borrow<Q>, Q: Hash + Eq + ?Sized` | O(log n) average; returns the priority only |
| `pub fn remove_entry<Q>(&mut self, key: &Q) -> Option<(TKey, TPriority)>` (same bounds) | O(log n) average |
| `pub fn len(&self) -> usize`, `pub fn is_empty(&self) -> bool` | O(1) |
| `pub fn clear(&mut self)` | O(n) |
| `pub fn iter(&self) -> KeyedPriorityQueueBorrowIter<'_, TKey, TPriority, S>` | O(n) whole |

Other public items: `enum Entry<'a, TKey: Eq + Hash, TPriority: Ord, S: BuildHasher>
{ Occupied(OccupiedEntry<…>), Vacant(VacantEntry<…>) }`, `OccupiedEntry`, `VacantEntry`,
`KeyedPriorityQueueIterator` (owned iterator, `IntoIterator` only for the default hasher),
`KeyedPriorityQueueBorrowIter`, `pub struct SetPriorityNotFoundError;` (unit struct; Clone,
Copy, Debug, Default, Display, Eq, Error, Ord, PartialEq, PartialOrd). Trait impls on the
queue: Clone, Debug, Default, FromIterator<(TKey, TPriority)> (O(n log n) average),
IntoIterator (default hasher only). No serde, no `Extend`, no `PartialEq`.

## Mapping to the bench workloads

| Workload | priority-queue 2.7.0 | keyed_priority_queue 0.4.2 | std `BinaryHeap` |
|---|---|---|---|
| build | `PriorityQueue::new()` + `push(k, p)` | `KeyedPriorityQueue::new()` + `push(k, p)` | `push((p, k))` |
| pop all | `pop()` | `pop()` | `pop()` |
| change priority | `change_priority(&k, p) -> Option<P>` | `set_priority(&k, p) -> Result<P, _>` | n/a |
| remove | `remove(&k) -> Option<(I, P)>` | `remove(&k) -> Option<P>` (or `remove_entry` for the pair) | n/a |
| peek | `peek()` | `peek()` | `peek()` |
| get priority | `get_priority(&k)` | `get_priority(&k)` | n/a |

Note: `remove` returns less on keyed_priority_queue (no key); for a strict like-for-like
comparison use `remove_entry`. My probe used `remove` (results in `performance-claims.md`).
