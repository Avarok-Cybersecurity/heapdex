# DoublePriorityQueue<I, P, H>: trait implementations

| Impl header | Semantics |
|---|---|
| `impl<I: Clone, P: Clone, H: Clone> Clone for DoublePriorityQueue<I, P, H>` | deep copy |
| `impl<I, P, H> Debug for DoublePriorityQueue<I, P, H> where I: Hash + Eq + Debug, P: Ord + Debug` | **no `H` bound** (unlike PQ); format below |
| `impl<I, P, H> Default for DoublePriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher + Default` | empty |
| `impl<I, P1, H1, P2, H2> PartialEq<DoublePriorityQueue<I, P2, H2>> for DoublePriorityQueue<I, P1, H1> where I: Hash + Eq, P1: Ord + PartialEq<P2>, Option<P1>: PartialEq<Option<P2>>, P2: Ord, H1: BuildHasher, H2: BuildHasher` | same rule as PQ: same length and same priority per item, order-insensitive |
| `impl<I, P, H> Eq for DoublePriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | marker |
| `impl<I, P, H> Extend<(I, P)> for DoublePriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | push semantics per pair (observed: a1 then extend `[a9, b0]` → len 2, a→9, `peek_min` b0) |
| `impl<I, P, H> FromIterator<(I, P)> for DoublePriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher + Default` | as PQ: last duplicate pair wins (item value and priority), slot of first occurrence |
| `impl<I, P, H> From<Vec<(I, P)>> for DoublePriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher + Default` | as PQ: first duplicate pair wins |
| `impl<I, P, H> From<PriorityQueue<I, P, H>> for DoublePriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | keeps elements and iteration order |
| `impl<I, P, H> From<DoublePriorityQueue<I, P, H>> for PriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | keeps elements and iteration order |
| `impl<I, P, H> IntoIterator for DoublePriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | `Item = (I, P)`, `IntoIter = IntoIter<I, P>` (core_iterators) |
| `impl<'a, I, P, H> IntoIterator for &'a DoublePriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | `Item = (&'a I, &'a P)`, `IntoIter = Iter<'a, I, P>` |
| `impl<'a, I, P, H> IntoIterator for &'a mut DoublePriorityQueue<I, P, H> where I: Hash + Eq, P: Ord, H: BuildHasher` | `Item = (&'a mut I, &'a mut P)`, `IntoIter = IterMut<'a, I, P, H>` (DPQ's) |
| `impl<I, P, H> Serialize for DoublePriorityQueue<I, P, H> where I: Hash + Eq + Serialize, P: Ord + Serialize, H: BuildHasher` | identical wire form to PQ |
| `impl<'de, I, P, H> Deserialize<'de> for DoublePriorityQueue<I, P, H> where I: Hash + Eq + Deserialize<'de>, P: Ord + Deserialize<'de>, H: BuildHasher + Default` | identical to PQ, same error texts (`expected A priority queue`), same panic on duplicate items |

Auto traits: `Send`/`Sync`/`Unpin`/`UnwindSafe`/`RefUnwindSafe` iff each of `I`, `P`, `H`
has it. Not `Copy`.

## Serialized form

Same as PQ (file 03): `Seq { len: Some(n) }` of `Tuple { len: 2 }` (item, priority) in
iteration order. JSON for pushes a3, b1, c2: `[["a",3],["b",1],["c",2]]`. `serde_test`
`assert_ser_tokens` with the PQ token list matches a DPQ holding the same pushes. A PQ
serialized form deserializes into a DPQ and vice versa.

## Debug format (observed; undocumented)

Unlike PQ, the output is a **bare map**, with no struct name:

    {Index(1): ("b", 1), Index(0): ("a", 3), Index(2): ("c", 2)}

(pushes a3, b1, c2). Empty: `{}`. Keys `Index(k)` give the element's iteration position;
entries are listed in the target's internal heap arrangement, first entry = current
minimum. More samples:

- pushes (1,10), (2,20), (3,30) → `{Index(0): (1, 10), Index(1): (2, 20), Index(2): (3, 30)}`
- pushes a3, b1, c4, d1, e5 →
  `{Index(1): ("b", 1), Index(4): ("e", 5), Index(2): ("c", 4), Index(3): ("d", 1), Index(0): ("a", 3)}`
- the same after `pop_min()` (removes b) →
  `{Index(3): ("d", 1), Index(1): ("e", 5), Index(2): ("c", 4), Index(0): ("a", 3)}`
- `{:#?}` for pushes a3, b1:

      {
          Index(
              1,
          ): (
              "b",
              1,
          ),
          Index(
              0,
          ): (
              "a",
              3,
          ),
      }

Recommendation as for PQ: keep the bounds no stricter than `I: Hash + Eq + Debug,
P: Ord + Debug` (no `H` bound), and do not chase byte-identical output.

## Trait count

PQ and DPQ each implement: Clone, Debug, Default, PartialEq (cross-`P`/cross-`H`), Eq,
Extend<(I, P)>, FromIterator<(I, P)>, From<Vec<(I, P)>>, From<the other queue>,
IntoIterator ×3, and with `serde` Serialize + Deserialize. That is 12 std impls + 2 serde
impls per type.
