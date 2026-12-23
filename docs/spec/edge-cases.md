# Edge cases recorded from priority-queue 2.7.0 (black-box)

All produced by my own probe programs in the spec lab (see `SOURCES.md`), debug build,
`std` + `serde`, `RandomState` hasher, unless noted. Every row was observed on 2.7.0 and was
stable across repeated runs.

Notation: `PQ[a3 b1 c2]` = a new `PriorityQueue<&str, i32>` after `push("a",3)`,
`push("b",1)`, `push("c",2)` in that order; `DPQ[...]` likewise for
`DoublePriorityQueue`. `K(1,"x")` = an item type whose `Hash`/`Eq` use only the number, so
the string is a payload that shows which instance was kept. "iter" = `iter()` order.
Rows marked **[tie]** or **[order]** record unspecified behaviour: heapdex need not match
them (docs say arbitrary); rows without a mark are contract.

## Push family

| # | Operations | Result |
|---|---|---|
| E01 | empty; push a5; push a5; push a9 | returns None, Some(5), Some(5); len 1; priority a = 9 |
| E02 | push K(1,"first") p1; push K(1,"second") p2 | second push returns Some(1); stored item "first", priority 2 |
| E03 | K(1,"first") p5; push_increase K(1,"inc") 7 | Some(5); stored "first", priority 7 |
| E04 | then push_increase 7 (equal) | Some(7), unchanged |
| E05 | then push_decrease 7 (equal) | Some(7), unchanged |
| E06 | then push_decrease K(1,"dec2") 3 | Some(7); stored "first", priority 3 |
| E07 | empty; push_increase x4; push_decrease y4 | None, None; len 2 |
| E08 | DPQ[a1 b2]; push_increase a0; push_decrease b9 | Some(0), Some(9) (arguments handed back, no change) |
| E09 | DPQ: push K(1,"orig") 1; push K(1,"new") 5 | Some(1); stored "orig", priority 5 |

## Changing priority

| # | Operations | Result |
|---|---|---|
| E10 | PQ[a1 b2]; change_priority("zz", 10) | None; len stays 2 (no insert) |
| E11 | PQ[a1 b2]; change_priority_by("zz", closure) | false; closure never called |
| E12 | PQ[a1 b2]; change_priority a→10 | Some(1) |
| E13 | then change_priority_by b += 100 | true; peek (b,102) |
| E14 | then change_priority_by b with a closure that does nothing | true |
| E15 | then change_priority b→102 (same value) | Some(102) |
| E16 | PQ[a1 b2 c3]; change_priority a→10; iter | [(a,10),(b,2),(c,3)] (slots unchanged) **[order]** |
| E17 | DPQ[a1 b2]; change_priority z; change_priority_by z; remove z | None, false, None |

## Empty queue and absent items

| # | Operations | Result |
|---|---|---|
| E18 | empty PQ: peek, pop, peek_mut, len, is_empty | None, None, None, 0, true |
| E19 | empty PQ: get, get_mut, get_priority, contains, remove (of "a") | None, None, None, false, None |
| E20 | empty PQ: pop_if(pred) | None; predicate not called |
| E21 | empty DPQ: peek_min, peek_max, pop_min, pop_max, pop_min_if | all None |
| E22 | PQ[a1 b2 c3]; remove z; remove b; len | None, Some((b,2)), 2 |
| E23 | then pop all | [(c,3),(a,1)] |

## Ties and orders

| # | Operations | Result |
|---|---|---|
| E24 | PQ[a1 b1 c1 d1 e1]; pop until empty | a, e, d, c, b **[tie]** |
| E25 | same; into_sorted_vec | [a, e, d, c, b] **[tie]** |
| E26 | same; peek | (a,1) **[tie]** |
| E27 | PQ[a2 b1 c2 d1 e2]; into_sorted_iter | [(a,2),(e,2),(c,2),(d,1),(b,1)] **[tie]** |
| E28 | DPQ[a1 b1 c1 d1]; peek_min, peek_max | (c,1), (b,1) **[tie]** |
| E29 | same; pop_min until empty | c, d, b, a **[tie]** |
| E30 | same; pop_max until empty | b, d, a, c **[tie]** |
| E31 | same; into_ascending / into_descending_sorted_vec | [c,d,b,a] / [b,d,a,c] **[tie]** |
| E32 | PQ[a3 b1 c4 d1 e5]; iter | [(a,3),(b,1),(c,4),(d,1),(e,5)] **[order]** |
| E33 | same; iter().rev() | [(e,5),(d,1),(c,4),(b,1),(a,3)] **[order]** |
| E34 | same; into_vec / into_iter | [a,b,c,d,e] / pairs in the same order **[order]** |
| E35 | same; remove b; iter | [(a,3),(e,5),(c,4),(d,1)] **[order]** |
| E36 | then pop (removes e); iter | [(a,3),(d,1),(c,4)] **[order]** |
| E37 | then into_sorted_vec | [c, a, d] |
| E38 | PQ[1:10 2:20 3:30]; retain(true) visit order | 1, 2, 3 **[order]** |

## Iterators

| # | Operations | Result |
|---|---|---|
| E39 | PQ of 3; iter: len, size_hint | 3, (0, None) |
| E40 | iter after one next: len | 2 (size_hint still (0, None)) |
| E41 | into_iter / drain after one next: len | 2 / 2 |
| E42 | into_sorted_iter of 3: size_hint | (0, None); no `len` (not ExactSize) |
| E43 | into_sorted_iter exhausted, then next twice | None, None |
| E44 | PQ[a1 b2 c3]; negate every priority via iter_mut; peek; into_sorted_vec | (a,-1); [a, b, c] |
| E45 | PQ[a1 b2 c3]; iter_mut, set first yielded priority to 100, drop early; peek | (a,100) |
| E46 | PQ[a1 b2 c3]; `for (_, p) in &mut q { *p *= 10 }`; into_sorted_iter | [(c,30),(b,20),(a,10)] |
| E47 | PQ[a1 b2 c3]; drain: len, first item; drop; len of queue | 3, (a,1); 0 |
| E48 | PQ[a1 b2 c3]; drain().rev() | [(c,3),(b,2),(a,1)] |
| E49 | DPQ[a3 b1 c2 d5 e4]; into_sorted_iter: len, next, next_back, next, len, next_back, next, next, next_back | 5, (b,1), (d,5), (c,2), 2, (e,4), (a,3), None, None |
| E50 | same; into_sorted_iter().rev() | [(d,5),(e,4),(a,3),(c,2),(b,1)] |
| E51 | DPQ[a3 b1 c2]; iter_mut: len before any call | 3 |
| E52 | DPQ[a3 b1 c2]; iter_mut; next; len | (a,3); 3 (defect #81: should be 2) |
| E53 | DPQ[a3 b1 c2]; iter_mut; next ×3; len; next | 3; None (defect) |
| E54 | DPQ[a3 b1 c2]; iter_mut().next_back() | debug: panic "attempt to subtract with overflow"; release: (a,3) (defect #80) |
| E55 | DPQ[a3 b1 c2]; iter_mut().rev().collect() | debug: same panic; release: [(a,3)] only (defect) |
| E56 | DPQ[a3 b1 c2 d5 e4]; iter_mut; first next is a, set its priority −10; drop; peek_min | (a,−10) |
| E57 | DPQ[a3 b1 c2 d5 e4]; iter / iter().rev() | a,b,c,d,e / e,d,c,b,a **[order]** |
| E58 | DPQ of 3; into_sorted_iter: len then after next | 3, 2 (size_hint (0, None) both times) |

## retain, extract_if, pop_if

| # | Operations | Result |
|---|---|---|
| E59 | PQ[a1 b2 c3 d4]; retain even priorities; into_sorted_iter | [(d,4),(b,2)] |
| E60 | PQ[a1 b2 c3 d4]; retain_mut: set a→50, drop priority 3; peek; sorted | (a,50); [(a,50),(d,4),(b,2)] |
| E61 | PQ[a1 b2 c3 d4]; extract_if(p ≥ 3): size_hint; first next; drop; remaining sorted | (0, None); (c,3); [(d,4),(b,2),(a,1)] (d not reached, kept) |
| E62 | PQ[a1 b2 c3 d4]; extract_if(odd) fully collected; remaining | [(a,1),(c,3)]; [(d,4),(b,2)] |
| E63 | PQ[Apples5 Bananas10]; extract_if whose predicate sets every visited p=15 and matches Apples (scenario of the docs example, re-run by me) | yields [(Apples,15)]; peek (Bananas,15); into_vec [Bananas] |
| E64 | PQ[a1 b5]; pop_if sets top priority 0 and returns false | None; peek (a,1) |
| E65 | then pop_if sets priority 77 and returns true; len | Some((a,77)); 1 |
| E66 | DPQ[a3 b1 c2 d5 e4]; pop_min_if sets b→100, false; peek_max, peek_min | None; (b,100), (c,2) |
| E67 | then pop_max_if(true) | Some((b,100)) |

Continued in `edge-cases-2.md`.
