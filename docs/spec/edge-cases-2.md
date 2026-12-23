# Edge cases recorded from priority-queue 2.7.0 (part 2)

Notation as in `edge-cases.md`.

## Bulk construction, extend, append

| # | Operations | Result |
|---|---|---|
| E68 | PQ[a1]; extend [a9, b2, a3] | len 2; priority a = 3 (each pair acts as push) |
| E69 | collect [a1, b2, a7] into PQ | len 2; a = 7; iter [(a,7),(b,2)] |
| E70 | PQ::from(vec [a1, b2, a7]) | len 2; a = 1; iter [(a,1),(b,2)] (first wins) |
| E71 | PQ::from(vec [a9, b2, a1]); pop all | [(a,9),(b,2)] |
| E72 | PQ::from(vec [a5, a6, a7]) | len 1; (a,5) |
| E73 | PQ::from(vec [c1 a3 b2 a0 c9]); iter; pop all | [(c,1),(a,3),(b,2)]; [(a,3),(b,2),(c,1)] |
| E74 | collect [c1 a3 b2 a0 c9] into PQ; iter | [(c,9),(a,0),(b,2)] |
| E75 | DPQ::from(vec [c1 a3 b2 a0 c9]); pop_min all | [(c,1),(b,2),(a,3)] |
| E76 | collect [K(1,"first") 1, K(2,"b") 2, K(1,"second") 7] (PQ and DPQ) | K1 stored as "second", priority 7 |
| E77 | ::from(vec of the same) (PQ and DPQ) | K1 stored as "first", priority 1 |
| E78 | empty PQ; extend with the same vec | K1 stored as "first", priority 7; len 2 |
| E79 | PQ[K(1,"orig") 1]; extend [K(1,"ext") 5] | K1 stored as "orig", priority 5 |
| E80 | collect (i, i % 2) for i in 0..5; into_sorted_vec | [1, 3, 0, 2, 4] **[tie]** |
| E81 | self PQ[a1 b2 c3] append other PQ[a100] | self sorted [(c,3),(b,2),(a,1)]; other len 0 |
| E82 | self PQ[a1] append other PQ[a100 b2 c3] | self sorted [(a,100),(c,3),(b,2)]; other len 0 |
| E83 | self PQ[a1 b1] append other PQ[a100 b100] (equal length) | self [(a,1),(b,1)] |
| E84 | self [K(1,"self") 1] append other [K(1,"other") 9, K(2,…) 9] | K1 stored "other", priority 9 |
| E85 | DPQ self[a1] append other[a100 b2 c3]; ascending vec | [b, c, a]; other len 0 |
| E86 | DPQ self[a1 b2 c3] append other[a100]; priority a | 1 |
| E87 | DPQ[a1]; extend [a9, b0] | len 2; a = 9; peek_min (b,0) |
| E88 | DPQ[x1 y2 z3]; retain priority ≠ 2 | len 2; min (x,1); max (z,3) |

## Equality and conversions

| # | Operations | Result |
|---|---|---|
| E89 | PQ[a1 b2 c3] == PQ[c3 a1 b2] | true |
| E90 | PQ[a1 b2 c3] == PQ[a1 b2 c4] | false |
| E91 | PQ[a1 b2 c3] == PQ[a1 b2], and reversed | false, false |
| E92 | DPQ[a1 b2] == DPQ[b2 a1] | true |
| E93 | PQ<_, _, RandomState>[1:10 2:20 3:30] == PQ<_, _, BuildHasherDefault<DefaultHasher>>[3:30 1:10 2:20] | true |
| E94 | PQ[a3 b1 c2] into DPQ: peek_min, peek_max, iter | (b,1), (a,3), [(a,3),(b,1),(c,2)] |
| E95 | that DPQ back into PQ: peek, iter | (a,3), [(a,3),(b,1),(c,2)] |
| E96 | clone of PQ[a1]; clear the original | original len 0; clone len 1 |
| E97 | `Default::default()` PQ | len 0 |

## Lookups, mutable access, ordering wrappers

| # | Operations | Result |
|---|---|---|
| E98 | PQ<String, i32> holding "k"→1: get_priority("k"), contains("k"), change_priority("k", 3), remove("k") with `&str` probes | Some(1), true, Some(1), Some(("k", 3)) |
| E99 | custom probe type implementing `equivalent::Equivalent<Key>` (via `indexmap::Equivalent`, same trait): get_priority | finds the element |
| E100 | PQ[K(1,"x") 1, K(2,"y") 2]; peek_mut renames payload of max; get_mut renames K1 | iter [(1,"changed1",1),(2,"changed",2)] |
| E101 | PQ with `Reverse` priorities a→Reverse(5), b→Reverse(1); pop | (b, Reverse(1)) |
| E102 | DPQ[a3 b1 c2 d5 e4]: peek_min, peek_max | (b,1), (d,5) |
| E103 | then pop_min, pop_max | (b,1), (d,5) |
| E104 | then ascending / descending vec | [c, a, e] / [e, a, c] |
| E105 | DPQ[x7]: peek_min, peek_max | both (x,7) |

## Capacity and errors

| # | Operations | Result |
|---|---|---|
| E106 | capacity of with_capacity(0), with_capacity(10), new() | 0, 10, 0 |
| E107 | PQ of 2: reserve(100) → capacity; shrink_to_fit → capacity; reserve_exact(5) → capacity | 112; 2; 7 (exact numbers are allocator/hash-table detail, only the ≥ guarantees are contract) |
| E108 | try_reserve(usize::MAX) | Err; Debug `TryReserveError { kind: IndexMap(TryReserveError { kind: CapacityOverflow }) }` |
| E109 | its Display | `memory allocation failed because the computed capacity exceeded the collection's maximum` |
| E110 | try_reserve_exact(usize::MAX / 2) | Err, same Debug and Display |
| E111 | try_reserve(10) | Ok(()) |
| E112 | reserve(usize::MAX) on an empty PQ | panics (message `Hash table capacity overflow`) |
| E113 | `TryReserveError::from(std error of Vec::<u8>::try_reserve(usize::MAX))` | Debug `TryReserveError { kind: Std(TryReserveError { kind: CapacityOverflow }) }`; same Display; `source()` None |

## Debug output

| # | Value | `{:?}` |
|---|---|---|
| E114 | PQ[a3 b1 c2] | `PriorityQueue { store: {Index(0): ("a", 3), Index(1): ("b", 1), Index(2): ("c", 2)} }` |
| E115 | empty PQ<i32, i32> | `PriorityQueue { store: {} }` |
| E116 | PQ[1:10 2:20 3:30] | `PriorityQueue { store: {Index(2): (3, 30), Index(0): (1, 10), Index(1): (2, 20)} }` |
| E117 | DPQ[a3 b1 c2] | `{Index(1): ("b", 1), Index(0): ("a", 3), Index(2): ("c", 2)}` |
| E118 | empty DPQ<i32, i32> | `{}` |
| E119 | DPQ[1:10 2:20 3:30] | `{Index(0): (1, 10), Index(1): (2, 20), Index(2): (3, 30)}` |

(`{:#?}` samples in files 03 and 05.) Debug rows are recorded, not required.

## serde

| # | Operations | Result |
|---|---|---|
| E120 | serde_json::to_string PQ[a3 b1 c2] | `[["a",3],["b",1],["c",2]]` |
| E121 | same for DPQ[a3 b1 c2] | `[["a",3],["b",1],["c",2]]` |
| E122 | empty PQ | `[]` |
| E123 | PQ[a3 b1 c2] after remove a | `[["c",2],["b",1]]` |
| E124 | serde_test tokens for PQ[a3 b1] (PQ and DPQ, ser and de) | Seq{len: Some(2)}, Tuple{len: 2}, Str("a"), I32(3), TupleEnd, Tuple{len: 2}, Str("b"), I32(1), TupleEnd, SeqEnd |
| E125 | tokens for empty PQ | Seq{len: Some(0)}, SeqEnd |
| E126 | de from Seq{len: None} containing Seq{len: Some(2)} String("a") I32(3) SeqEnd | PQ with a→3 |
| E127 | from_str DPQ `[["x",4],["y",2]]`: peek_min, peek_max | (y,2), (x,4) |
| E128 | from_str `[]` (PQ and DPQ) | empty queue |
| E129 | from_str `{"a":1}` | Err `invalid type: map, expected A priority queue at line 1 column 0` |
| E130 | from_str `5` | Err ``invalid type: integer `5`, expected A priority queue at line 1 column 1`` |
| E131 | from_str `[["a"]]` | Err `invalid length 1, expected a tuple of size 2 at line 1 column 6` |
| E132 | from_str `[["a",1,2]]` | Err `trailing characters at line 1 column 9` |
| E133 | from_str `[{"0":"a","1":1}]` | Err `invalid type: map, expected a tuple of size 2 at line 1 column 1` |
| E134 | from_str `[["a",1],["b",5],["a",9]]` (PQ and DPQ) | **panic** `called Option::unwrap() on a None value` (defect) |
| E135 | from_str `[["a",1],["a",9]]` and `[["a",9],["b",5],["a",1]]` | same panic (defect) |

## no_std (default-features = false)

| # | Attempt | Result |
|---|---|---|
| E136 | name `PriorityQueue<u32, u32>` (two args) | compile error E0107: 3 generic arguments needed |
| E137 | `PriorityQueue::new()` / `with_capacity(4)` | compile error E0599: no such associated function |
| E138 | `with_default_hasher()` with `BuildHasherDefault<twox_hash::XxHash64>`, push, try_reserve | compiles |
| E139 | `TryReserveError: core::error::Error` | not satisfied (E0277) |
| E140 | `TryReserveError: Display + Debug + Clone + Eq`; `From<alloc::collections::TryReserveError>` | compile |
| E141 | `Serialize + DeserializeOwned` for PQ with serde `default-features = false` | compile |
| E142 | `From<Vec>` and `collect()` with a custom default hasher | compile |
| E143 | `priority_queue::priority_queue::iterators::IntoSortedIter<u32, u32>` (two args) | E0107 (default `H` absent) |
