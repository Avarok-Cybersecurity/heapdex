# PriorityQueue<I, P, H>: trait implementations

Exact impl headers (as rendered by rustdoc), then the observed semantics.

## Std traits

| Impl header | Semantics |
|---|---|
| `impl<I: Clone, P: Clone, H: Clone> Clone for PriorityQueue<I, P, H>` | deep copy; `clone_from` is the default |
| `impl<I: Debug, P: Debug, H: Debug> Debug for PriorityQueue<I, P, H>` | see "Debug format" below. Note the `H: Debug` bound (`RandomState` is `Debug`) |
| `impl<I, P, H> Default for PriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher + Default` | empty queue; no `P: Default` needed |
| `impl<I, P1, H1, P2, H2> PartialEq<PriorityQueue<I, P2, H2>> for PriorityQueue<I, P1, H1> where I: Hash + Eq, P1: Ord + PartialEq<P2>, Option<P1>: PartialEq<Option<P2>>, P2: Ord, H1: BuildHasher, H2: BuildHasher` | see "Equality" |
| `impl<I, P, H> Eq for PriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | marker |
| `impl<I, P, H> Extend<(I, P)> for PriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | `fn extend<T: IntoIterator<Item = (I, P)>>(&mut self, iter: T)`; each pair behaves like `push` (later pair's priority wins, stored item kept) |
| `impl<I, P, H> FromIterator<(I, P)> for PriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher + Default` | `fn from_iter<IT>(iter: IT) -> Self where IT: IntoIterator<Item = (I, P)>`; duplicates: the **last** pair wins entirely (its item value *and* its priority), but the element keeps the slot of the first occurrence. Note this differs from `extend`, which keeps the stored item value |
| `impl<I, P, H> From<Vec<(I, P)>> for PriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher + Default` | `fn from(vec: Vec<(I, P)>) -> Self`; duplicates: the **first** pair wins entirely (item value and priority); later duplicates are dropped (differs from `FromIterator`!) |
| `impl<I, P, H> From<DoublePriorityQueue<I, P, H>> for PriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | `fn from(pq: DoublePriorityQueue<I, P, H>) -> Self`; same elements and same iteration order (observed) |
| `impl<I, P, H> From<PriorityQueue<I, P, H>> for DoublePriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | reverse conversion, same observations |
| `impl<I, P, H> IntoIterator for PriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | `type Item = (I, P)`, `type IntoIter = IntoIter<I, P>` (core_iterators), arbitrary order (observed: iteration order) |
| `impl<'a, I, P, H> IntoIterator for &'a PriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | `type Item = (&'a I, &'a P)`, `type IntoIter = Iter<'a, I, P>` |
| `impl<'a, I, P, H> IntoIterator for &'a mut PriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | `type Item = (&'a mut I, &'a mut P)`, `type IntoIter = IterMut<'a, I, P, H>`; heap rebuilt on drop |

Not implemented: `Hash`, `PartialOrd`, `Ord`, `Index`, `From<[(I, P); N]>`, `From<BinaryHeap>`,
`From<HashMap>`, `From<IndexMap>`, `Extend<(&I, &P)>`, `Copy`.

### Duplicates in bulk construction (observed, compat-relevant)

| Input (in order) | `From<Vec>` | `collect()` / `extend` on empty |
|---|---|---|
| `[(a,1), (b,2), (a,7)]` | len 2, a→1, iter `[(a,1),(b,2)]` | len 2, a→7, iter `[(a,7),(b,2)]` |
| `[(a,9), (b,2), (a,1)]` | a→9 | a→1 |
| `[(a,5), (a,6), (a,7)]` | len 1, a→5 | len 1, a→7 |
| `[(c,1),(a,3),(b,2),(a,0),(c,9)]` | iter `[(c,1),(a,3),(b,2)]` | iter `[(c,9),(a,0),(b,2)]` |

Item values (with an item type whose `Eq` ignores a payload): `From<Vec>` keeps the first
payload, `collect()` keeps the last payload, `extend` into a queue that already holds the
item keeps the stored payload (and takes the new priority), `push` likewise.

In both cases the resulting queue is a valid heap (pops come out in correct order) and the
slot order is first-occurrence order. heapdex: reproduce both rules exactly (the difference
is a public behaviour, even if accidental).

### Equality

- Two queues are equal iff they have the same length and every item of `self` is present in
  `other` with an equal priority. Order of insertion, heap layout and hasher type do not
  matter (observed: same pairs inserted in different order → equal; a `RandomState` queue
  equals a `BuildHasherDefault<DefaultHasher>` queue with the same pairs).
- Different priority for one item → not equal; a strict subset → not equal both ways.

### Debug format (observed; undocumented)

Single-line `{:?}` for a queue built by `push(a,3)`, `push(b,1)`, `push(c,2)` on `&str`/`i32`:

    PriorityQueue { store: {Index(0): ("a", 3), Index(1): ("b", 1), Index(2): ("c", 2)} }

Empty: `PriorityQueue { store: {} }`. `{:#?}` is the standard pretty form of the same
structure, e.g. for a3,b1:

    PriorityQueue {
        store: {
            Index(
                0,
            ): (
                "a",
                3,
            ),
            Index(
                1,
            ): (
                "b",
                1,
            ),
        },
    }

How to read it: a struct named `PriorityQueue` with one field `store` printed as a map. Map
keys print as `Index(k)` where `k` is the element's position in iteration order (file 01);
values are `(item, priority)` tuples. Entries are listed in the target's internal heap
arrangement, first entry = the current maximum. More samples:

- push (1,10), (2,20), (3,30) →
  `PriorityQueue { store: {Index(2): (3, 30), Index(0): (1, 10), Index(1): (2, 20)} }`
- push a3,b1,c4,d1,e5 then `remove("b")` →
  `PriorityQueue { store: {Index(1): ("e", 5), Index(2): ("c", 4), Index(0): ("a", 3), Index(3): ("d", 1)} }`
- push x1, y2, then `change_priority("x", 3)` →
  `PriorityQueue { store: {Index(0): ("x", 3), Index(1): ("y", 2)} }`

Recommendation: do not chase byte-identical Debug output (it would pin heapdex to the
target's heap layout). Keep the `Debug` bounds **no stricter** than
`I: Debug, P: Debug, H: Debug` so every caller that compiles today still compiles.

## serde (feature `serde`)

| Impl header |
|---|
| `impl<I, P, H> Serialize for PriorityQueue<I, P, H> where I: Hash + Eq + Serialize, P: Ord + Serialize, H: BuildHasher` |
| `impl<'de, I, P, H> Deserialize<'de> for PriorityQueue<I, P, H> where I: Hash + Eq + Deserialize<'de>, P: Ord + Deserialize<'de>, H: BuildHasher + Default` |

The serde traits are from `serde` 1.x (rendered as `serde_core::…`, which `serde` re-exports).

**Serialized form**: a sequence with known length `len()`, each element a 2-tuple
`(item, priority)`, in iteration order (file 01). The `serde_test` token stream for a queue
with pushes a3 then b1 (verified with `assert_tokens`, both directions):

    Seq { len: Some(2) },
      Tuple { len: 2 }, Str("a"), I32(3), TupleEnd,
      Tuple { len: 2 }, Str("b"), I32(1), TupleEnd,
    SeqEnd

Empty queue: `Seq { len: Some(0) }, SeqEnd`. JSON (serde_json) examples:

- pushes a3, b1, c2 → `[["a",3],["b",1],["c",2]]`
- the same after `remove("a")` → `[["c",2],["b",1]]` (last element took the slot)
- empty → `[]`

**Deserialization**: accepts any serde sequence (length hint optional: `Seq { len: None }`
with inner `Seq` elements also works) of 2-element tuples; inserts each pair; the heap
order is rebuilt so peeks/pops are correct (DPQ example: `[["x",4],["y",2]]` →
`peek_min` y2, `peek_max` x4). Error messages through serde_json:

| Input | Error text |
|---|---|
| `{"a":1}` | `invalid type: map, expected A priority queue at line 1 column 0` |
| `5` | ``invalid type: integer `5`, expected A priority queue at line 1 column 1`` |
| `[["a"]]` | `invalid length 1, expected a tuple of size 2 at line 1 column 6` |
| `[["a",1,2]]` | `trailing characters at line 1 column 9` |
| `[{"0":"a","1":1}]` | `invalid type: map, expected a tuple of size 2 at line 1 column 1` |

So the outer visitor's `expecting` text is exactly `A priority queue` (capital A); the inner
messages are those of serde's own `(I, P)` tuple impl.

**Duplicate items in the input**: the target **panics** (`called Option::unwrap() on a None
value`) for `[["a",1],["b",5],["a",9]]`, `[["a",1],["a",9]]` and
`[["a",9],["b",5],["a",1]]`. That is a defect; no test can depend on it. heapdex choice
(record it in heapdex docs): either push semantics (last wins) or a `de::Error::custom`
error. Recommended: last wins, same as `FromIterator`.

## Auto traits (as rendered)

- `Send` iff `I: Send, P: Send, H: Send`; `Sync` iff `I: Sync, P: Sync, H: Sync`.
- `Unpin` iff `I, P, H: Unpin`; `UnwindSafe` iff `I, P, H: UnwindSafe`; `RefUnwindSafe`
  iff `I, P, H: RefUnwindSafe`.
- Not `Copy`. No `unsafe impl Send/Sync` beyond the auto rules.
