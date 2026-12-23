//! Contract rows of docs/spec/edge-cases*.md for DoublePriorityQueue, plus the two
//! iterator defects of priority-queue 2.7.0 that heapdex does not share (#80, #81).

use heapdex::DoublePriorityQueue;

fn dpq(pairs: &[(&'static str, i32)]) -> DoublePriorityQueue<&'static str, i32> {
    pairs.iter().copied().collect()
}

#[test]
fn e21_empty_ends() {
    let mut q: DoublePriorityQueue<&str, i32> = DoublePriorityQueue::new();
    assert_eq!((q.peek_min(), q.peek_max()), (None, None));
    assert_eq!((q.pop_min(), q.pop_max()), (None, None));
    assert_eq!(q.pop_min_if(|_, _| unreachable!()), None);
    assert_eq!(q.pop_max_if(|_, _| unreachable!()), None);
}

#[test]
fn e49_e50_sorted_iter_is_double_ended_and_exact() {
    let q = dpq(&[("a", 3), ("b", 1), ("c", 2), ("d", 5), ("e", 4)]);
    let mut it = q.clone().into_sorted_iter();
    assert_eq!(it.len(), 5);
    assert_eq!(
        (it.next(), it.next_back(), it.next()),
        (Some(("b", 1)), Some(("d", 5)), Some(("c", 2)))
    );
    assert_eq!(it.len(), 2);
    assert_eq!(
        (it.next_back(), it.next(), it.next(), it.next_back()),
        (Some(("e", 4)), Some(("a", 3)), None, None)
    );
    let rev: Vec<_> = q.into_sorted_iter().rev().collect();
    assert_eq!(rev, [("d", 5), ("e", 4), ("a", 3), ("c", 2), ("b", 1)]);
}

#[test]
fn iter_mut_len_and_next_back_work() {
    let mut q = dpq(&[("a", 3), ("b", 1), ("c", 2)]);
    let mut it = q.iter_mut();
    assert_eq!(it.len(), 3);
    assert_eq!(it.next().map(|(i, p)| (*i, *p)), Some(("a", 3)));
    assert_eq!(it.len(), 2);
    assert_eq!(it.next_back().map(|(i, p)| (*i, *p)), Some(("c", 2)));
    assert_eq!(it.size_hint(), (1, Some(1)));
    let all: Vec<_> = q.iter_mut().rev().map(|(i, _)| *i).collect();
    assert_eq!(all, ["c", "b", "a"]);
}

#[test]
fn e56_e66_e67_changes_through_iterators_and_predicates_are_kept() {
    let mut q = dpq(&[("a", 3), ("b", 1), ("c", 2), ("d", 5), ("e", 4)]);
    if let Some((_, p)) = q.iter_mut().next() {
        *p = -10;
    }
    assert_eq!(q.peek_min(), Some((&"a", &-10)));
    let mut q = dpq(&[("a", 3), ("b", 1), ("c", 2), ("d", 5), ("e", 4)]);
    let refused = q.pop_min_if(|_, p| {
        *p = 100;
        false
    });
    assert_eq!(refused, None);
    assert_eq!(
        (q.peek_max(), q.peek_min()),
        (Some((&"b", &100)), Some((&"c", &2)))
    );
    assert_eq!(q.pop_max_if(|_, _| true), Some(("b", 100)));
}

#[test]
fn e102_e105_both_ends() {
    let mut q = dpq(&[("a", 3), ("b", 1), ("c", 2), ("d", 5), ("e", 4)]);
    assert_eq!(
        (q.peek_min(), q.peek_max()),
        (Some((&"b", &1)), Some((&"d", &5)))
    );
    assert_eq!((q.pop_min(), q.pop_max()), (Some(("b", 1)), Some(("d", 5))));
    assert_eq!(q.clone().into_ascending_sorted_vec(), ["c", "a", "e"]);
    assert_eq!(q.into_descending_sorted_vec(), ["e", "a", "c"]);
    let one = dpq(&[("x", 7)]);
    assert_eq!(one.peek_min(), one.peek_max());
    let mut q = dpq(&[("a", 3), ("b", 1)]);
    assert_eq!(q.peek_min_mut().map(|(i, _)| *i), Some("b"));
    assert_eq!(q.peek_max_mut().map(|(i, _)| *i), Some("a"));
}

#[test]
fn e85_e88_append_extend_retain() {
    let mut a = dpq(&[("a", 1)]);
    let mut b = dpq(&[("a", 100), ("b", 2), ("c", 3)]);
    a.append(&mut b);
    assert_eq!(
        (a.clone().into_ascending_sorted_vec(), b.len()),
        (vec!["b", "c", "a"], 0)
    );
    let mut a = dpq(&[("a", 1), ("b", 2), ("c", 3)]);
    a.append(&mut dpq(&[("a", 100)]));
    assert_eq!(a.get_priority("a"), Some(&1));
    let mut q = dpq(&[("a", 1)]);
    q.extend([("a", 9), ("b", 0)]);
    assert_eq!(
        (q.len(), q.get_priority("a"), q.peek_min()),
        (2, Some(&9), Some((&"b", &0)))
    );
    let mut q = dpq(&[("x", 1), ("y", 2), ("z", 3)]);
    q.retain(|_, p| *p != 2);
    assert_eq!(
        (q.len(), q.peek_min(), q.peek_max()),
        (2, Some((&"x", &1)), Some((&"z", &3)))
    );
}
