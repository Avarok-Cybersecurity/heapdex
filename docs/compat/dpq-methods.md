# DoublePriorityQueue: inherent methods (44)

Part of the [compatibility table](../COMPAT.md). Signatures and impl-block bounds match the
target method for method. Block names follow `docs/spec/04-dpq-api.md`:

- **D-std**: `impl<I, P> DoublePriorityQueue<I, P>` with `P: Ord, I: Hash + Eq`, only under `std`.
- **D-defh**: `P: Ord, I: Hash + Eq, H: BuildHasher + Default`.
- **D-h** / **D-full**: `P: Ord, I: Hash + Eq, H: BuildHasher`.
- **D-none**: no bounds. **D-ord**: `P: Ord`. **D-hash**: `H: BuildHasher`.
  **D-ordh**: `P: Ord, H: BuildHasher`.

Where the bounds differ from the `PriorityQueue` method of the same name (`clear` and
`into_vec` need D-full here), heapdex keeps the DPQ bounds. Contracts shared with
`PriorityQueue` are described once, in [PriorityQueue methods](pq-methods.md). "Tie" means
the order among equal priorities, which is unspecified in both crates.

| Item | priority-queue 2.7.0 | heapdex | Status | Note |
|---|---|---|---|---|
| `new()` | D-std | identical | same | `04-dpq-api.md` |
| `with_capacity(capacity)` | D-std | identical guarantee | same | exact count: see `capacity` |
| `with_default_hasher()` | D-defh | identical | same | `04-dpq-api.md` |
| `with_capacity_and_default_hasher(capacity)` | D-defh | identical | same | `04-dpq-api.md` |
| `const fn with_hasher(hash_builder)` | D-h; `const fn` | identical, also `const fn` | same | `04-dpq-api.md` |
| `with_capacity_and_hasher(capacity, hash_builder)` | D-h | identical | same | `04-dpq-api.md` |
| `capacity()` | D-none; lower bound, target's own numbers | D-none; same guarantee, own numbers | differs | only the `>=` guarantees are contract. E106, E107 |
| `shrink_to_fit()` | D-none | identical | same | `04-dpq-api.md` |
| `reserve(additional)` | D-none; panics on overflow with `Hash table capacity overflow` | same guarantee; panics with heapdex's own message | differs | E112 |
| `reserve_exact(additional)` | D-none | identical guarantee | same | `04-dpq-api.md` |
| `try_reserve(additional)` | D-none; `Result<(), TryReserveError>` | identical | same | E108, E111 |
| `try_reserve_exact(additional)` | D-none | identical | same | E110 |
| `len()` | D-none | identical | same | E21 |
| `is_empty()` | D-none | identical | same | E21 |
| `iter()` | D-none; `core_iterators::Iter`, insertion order with swap-with-last | identical order | same | E57 |
| `drain()` | D-none; as PQ | identical | same | `04-dpq-api.md` |
| `iter_mut()` | D-ord; DPQ `IterMut`, heap rebuilt on drop | identical method | same | the iterator's `next_back` and `len` defects are rows in [iterators](iterators.md). E56 |
| `peek_min()` | D-none; lowest pair, O(1) | identical | same | tie: which equal-min pair. E21, E28, E102, E105 |
| `peek_max()` | D-ord; greatest pair, O(1) | identical | same | tie as above. E21, E28, E102, E105 |
| `peek_min_mut()` | D-hash; `Option<(&mut I, &P)>` | identical | same | `04-dpq-api.md` |
| `peek_max_mut()` | D-ordh; `Option<(&mut I, &P)>` | identical | same | `04-dpq-api.md` |
| `pop_min()` | D-ord | identical | same | tie order. E21, E29, E103 |
| `pop_max()` | D-ord | identical | same | tie order. E21, E30, E103 |
| `pop_min_if(f)` | D-full; `pop_if` applied to the min; refusal repairs order | identical | same | E21, E66 |
| `pop_max_if(f)` | D-full; `pop_if` applied to the max | identical | same | E67 |
| `into_ascending_sorted_vec()` | D-ord; lowest to highest | identical | same | tie order. E31, E104 |
| `into_descending_sorted_vec()` | D-ord; highest to lowest | identical | same | tie order. E31, E104 |
| `into_sorted_iter()` | D-ord; ascending, `next_back` takes the max | identical | same | E49, E50 |
| `into_vec()` | D-full; items in iteration order | identical order | same | `04-dpq-api.md` |
| `push(item, priority)` | D-full; as PQ, stored item kept | identical | same | E09 |
| `push_increase(item, priority)` | D-full; as PQ | identical | same | E08 |
| `push_decrease(item, priority)` | D-full; as PQ | identical | same | E08 |
| `change_priority(item, new_priority)` | D-full; absent: `None`, no insert | identical | same | E17 |
| `change_priority_by(item, priority_setter)` | D-full; absent: `false`, closure not called | identical | same | E17 |
| `get_priority(item)` | D-full | identical | same | `04-dpq-api.md` |
| `contains(item)` | D-full | identical | same | `04-dpq-api.md` |
| `get(item)` | D-full; stored item and priority | identical | same | `04-dpq-api.md` |
| `get_mut(item)` | D-full; `Option<(&mut I, &P)>` | identical | same | `04-dpq-api.md` |
| `remove(item)` | D-full; absent: `None` | identical | same | E17 |
| `retain(predicate)` | D-full | identical | same | E88 |
| `retain_mut(predicate)` | D-full | identical | same | `04-dpq-api.md` |
| `extract_if(predicate)` | D-full; DPQ `ExtractIf`, heap repaired on drop | identical; leaking it stays memory-safe | same | `04-dpq-api.md` |
| `clear()` | D-full | identical | same | `04-dpq-api.md` |
| `append(other)` | D-full; same length rule as PQ | identical rule | same | E85, E86 |

The target has no `peek`, `pop`, `pop_if` or `into_sorted_vec` on this type; neither does
the compatibility surface of heapdex.
