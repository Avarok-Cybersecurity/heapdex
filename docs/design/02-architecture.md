# 02 Architecture

## One store, two heap disciplines

Both queues are the same indexed store with a different ordering discipline:

```
Store<I, H>             items: Vec<I>       insertion ("slot") order, swap-remove
                        filed: Vec<Filed>   the item's hash and its table bucket
                        index: Index        hash -> slot (below; no hashing on resize)
                        hasher: H
Heap<P, D>              nodes: Vec<Node<P>> Node { priority: P, slot: usize }, in heap order
                        pos: Vec<usize>     slot -> index of its node in `nodes`
D = Max4                PriorityQueue: a 4-ary max-heap
D = MinMax              DoublePriorityQueue: a min-max heap (Atkinson et al., 1986)
```

The priority lives **inside the heap node**, next to the slot number. Every comparison a
sift makes reads contiguous memory: the four children of node `i` are `nodes[4i+1..=4i+4]`,
one or two cache lines. The item is touched only when it is looked up, returned or dropped.

## Invariants

1. `items`, `filed` and `pos` have the same length `n`; `nodes` has length `n`.
2. `pos` and the `slot` fields are inverse permutations: `nodes[pos[s]].slot == s`.
3. `index` holds exactly the slots `0..n`, slot `s` in bucket `filed[s].bucket` under
   `filed[s].hash`, which is the hash of `items[s]` under `hasher`, mixed.
4. `nodes` satisfies the discipline's order (max-heap or min-max heap) whenever the
   `unordered` marker is clear. `iter_mut`, `extract_if`, `retain`, bulk inserts and every
   sift set it before user code can run and clear it when the order holds again. While it is
   set, the next operation that relies on the order rebuilds the heap first (O(n)), and
   `peek`/`peek_min`/`peek_max`, which have no `P: Ord` bound, find the ends with linear scans
   captured where `P: Ord` was known.

Invariants 1–3 hold after every statement that user code can observe, including when a user
`Ord`, `Hash`, `Eq` or closure panics: hashing and lookups happen before anything is
mutated, and a sift is a sequence of swaps, each followed by the two `pos` writes it implies,
with comparisons (the only user code) between them. A caught panic can leave invariant 4
broken (wrong order), never 1–3 (memory and bookkeeping). No `unsafe` anywhere.

## Operations

- **push**: hash once; probe the table. Present: replace the priority in its node and
  re-sift that node. Absent: append to `items`/`filed`, insert into the table, append a
  node, sift up.
- **pop / pop_min / pop_max**: take the node at the end, move it to the root (or to the
  max position), sift; then swap-remove the slot from `items`/`filed`/`pos` and repoint the
  one table entry and the one node of the element that moved into the freed slot. Each
  slot records its bucket, so neither table update probes the table or calls the user's
  `Hash`/`Eq`; an entry moves only when the table is resized, which records every bucket anew.
- **change_priority / remove**: one hash and one probe, then the same node fix-up.
- **iter_mut / retain / extract_if**: first permute `nodes` so that `nodes[s].slot == s`
  (an O(n) cycle walk). Items and priorities are then two slices in the same order and can be
  borrowed mutably side by side without `unsafe`. There is no `Drop` repair: the yielded
  references may outlive the iterator (the signature allows it), so the rebuild waits for the
  next operation that needs the order, by which time every write has landed. A leaked
  iterator or a caught panic is handled the same way.
- **retain / retain_mut**: keep the survivors' relative order (as `Vec::retain`), using slot
  swaps that repoint the table through the recorded bucket indices.
- **into_iter / drain / serialize**: the same alignment, then two vector iterators zipped,
  which gives double-ended, exact-size iterators in slot order.

## The hash table

Buckets come in groups of seven. A group's tags are one `u64`: a byte per bucket (0 when free, else
the top bit and seven bits of the hash) and, in the eighth, the number of entries that belong to the
group but found it full and went on. The slots are a separate `Vec<[u32; 8]>`, one array per group. A
lookup copies the array while it reads the tags, so the two come from memory at once, not one after the
other. The mixed hash, as a fraction of 2^32, times the number of groups is the home group, so that number
need not be a power of two; a lookup compares seven tags at once with integer arithmetic, and goes on
to the next group only if the counter is not 0. Removing an entry frees its byte and counts down the
groups it had passed, so there are no tombstones and no rehash under a steady load. A counter that
reached 255 stays there, which costs a longer lookup, never a wrong one.

Hashes are mixed (`spread`) because many hashers pass an integer through: the table takes the group
from the top bits, which such hashers leave at 0. Every access is a checked index; there is no `unsafe`.

A table holds 7 × 2^k entries, four per group, and doubles when it is full. Four of seven buckets leave few
groups full, so nearly every lookup ends in its home group. Those are also the sizes at which hashbrown
doubles. Each slot keeps 32 bits of its hash and a 32-bit bucket, 8 bytes in all: a queue holds at most
1,879,048,192 items, and asking for more is the capacity overflow that `reserve` reports.

## Heap disciplines

`Max4`: 4-ary max-heap; parent of `i` is `(i - 1) / 4`. Sift-up compares with the parent,
sift-down picks the greatest of up to four children. Building is bottom-up from the last
parent.

`MinMax`: levels alternate between min levels (even depth) and max levels. The minimum is the
root; the maximum is the greater of the root's children. A node changed at position `i` is
repaired by: if it is on a min level and greater than its parent (a max level), swap them,
bubble the parent position up along max levels and trickle the old parent value down from
`i`; mirror for max levels; otherwise bubble up along same-type grandparents and, if it did
not move, trickle down. This one routine serves push (`i = n - 1`), removal at `i` (the last
node moved into `i`) and every priority change.

## Module map

`src/store/` (items, hashes, buckets), `src/index/` (the hash table), `src/heap/{mod,max4,minmax}.rs`
(nodes, positions, disciplines), `src/indexed/` (the queue core: keyed, bulk, parts),
`src/priority_queue/` and
`src/double_priority_queue/` (the public types: thin delegation with the target's exact
impl-block bounds), `src/core_iterators.rs`, `src/serde_impls.rs`, `src/error.rs`.
