//! Contract rows of docs/spec/edge-cases*.md for PriorityQueue (rows marked [tie] or
//! [order] that the spec leaves open are not asserted). Test names carry the row id.

use std::hash::{Hash, Hasher};

use heapdex::PriorityQueue;

/// An item whose identity is the number; the text is a payload showing which copy is kept.
#[derive(Clone, Debug)]
struct K(u32, &'static str);

impl PartialEq for K {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for K {}
impl Hash for K {
    fn hash<S: Hasher>(&self, state: &mut S) {
        self.0.hash(state);
    }
}

fn pq(pairs: &[(&'static str, i32)]) -> PriorityQueue<&'static str, i32> {
    let mut q = PriorityQueue::new();
    for &(i, p) in pairs {
        q.push(i, p);
    }
    q
}

fn stored(q: &PriorityQueue<K, i32>, id: u32) -> (&'static str, i32) {
    let (k, p) = q.get(&K(id, "")).unwrap();
    (k.1, *p)
}

#[test]
fn e01_e02_push_keeps_the_stored_item_and_takes_the_priority() {
    let mut q = PriorityQueue::new();
    assert_eq!(q.push(K(1, "first"), 1), None);
    assert_eq!(q.push(K(1, "second"), 2), Some(1));
    assert_eq!((q.len(), stored(&q, 1)), (1, ("first", 2)));
}

#[test]
fn e03_e08_push_increase_and_decrease() {
    let mut q = PriorityQueue::new();
    q.push(K(1, "first"), 5);
    assert_eq!(q.push_increase(K(1, "inc"), 7), Some(5));
    assert_eq!(stored(&q, 1), ("first", 7));
    assert_eq!(q.push_increase(K(1, "x"), 7), Some(7));
    assert_eq!(q.push_decrease(K(1, "x"), 7), Some(7));
    assert_eq!(q.push_decrease(K(1, "dec"), 3), Some(7));
    assert_eq!(stored(&q, 1), ("first", 3));
    assert_eq!(q.push_increase(K(1, "x"), 0), Some(0));
    assert_eq!(q.push_decrease(K(1, "x"), 9), Some(9));
    assert_eq!(q.push_increase(K(2, "new"), 4), None);
}

#[test]
fn e10_e15_change_priority() {
    let mut q = pq(&[("a", 1), ("b", 2)]);
    assert_eq!(q.change_priority("zz", 10), None);
    assert_eq!(q.len(), 2);
    let mut called = false;
    assert!(!q.change_priority_by("zz", |_| called = true));
    assert!(!called);
    assert_eq!(q.change_priority("a", 10), Some(1));
    assert!(q.change_priority_by("b", |p| *p += 100));
    assert_eq!(q.peek(), Some((&"b", &102)));
    assert!(q.change_priority_by("b", |_| {}));
    assert_eq!(q.change_priority("b", 102), Some(102));
}

#[test]
fn e18_e23_empty_and_absent() {
    let mut q: PriorityQueue<&str, i32> = PriorityQueue::new();
    assert_eq!(q.peek(), None);
    assert_eq!(q.pop(), None);
    assert!(q.peek_mut().is_none());
    assert_eq!((q.len(), q.is_empty()), (0, true));
    assert_eq!(
        (q.get("a"), q.get_priority("a"), q.contains("a")),
        (None, None, false)
    );
    assert_eq!(q.remove("a"), None);
    assert!(q.get_mut("a").is_none());
    assert_eq!(
        q.pop_if(|_, _| unreachable!("not called on an empty queue")),
        None
    );
    let mut q = pq(&[("a", 1), ("b", 2), ("c", 3)]);
    assert_eq!(q.remove("z"), None);
    assert_eq!(q.remove("b"), Some(("b", 2)));
    assert_eq!(q.len(), 2);
    assert_eq!(
        q.into_sorted_iter().collect::<Vec<_>>(),
        [("c", 3), ("a", 1)]
    );
}

#[test]
fn e32_e37_iteration_order_is_insertion_order_with_swap_on_removal() {
    let mut q = pq(&[("a", 3), ("b", 1), ("c", 4), ("d", 1), ("e", 5)]);
    let order =
        |q: &PriorityQueue<&'static str, i32>| q.iter().map(|(i, p)| (*i, *p)).collect::<Vec<_>>();
    assert_eq!(
        order(&q),
        [("a", 3), ("b", 1), ("c", 4), ("d", 1), ("e", 5)]
    );
    assert_eq!(q.iter().rev().map(|(i, _)| *i).collect::<String>(), "edcba");
    q.remove("b");
    assert_eq!(order(&q), [("a", 3), ("e", 5), ("c", 4), ("d", 1)]);
    q.pop();
    assert_eq!(order(&q), [("a", 3), ("d", 1), ("c", 4)]);
    assert_eq!(q.into_sorted_vec(), ["c", "a", "d"]);
}

#[test]
fn e39_e48_iterators_report_exact_lengths_and_repair_on_next_use() {
    let q = pq(&[("a", 1), ("b", 2), ("c", 3)]);
    let mut it = q.iter();
    assert_eq!((it.len(), it.size_hint()), (3, (3, Some(3))));
    it.next();
    assert_eq!((it.len(), it.size_hint()), (2, (2, Some(2))));
    let mut q2 = q.clone();
    q2.iter_mut().for_each(|(_, p)| *p = -*p);
    assert_eq!(q2.peek(), Some((&"a", &-1)));
    assert_eq!(q2.into_sorted_vec(), ["a", "b", "c"]);
    let mut q3 = q.clone();
    if let Some((_, p)) = q3.iter_mut().next() {
        *p = 100;
    }
    assert_eq!(q3.peek(), Some((&"a", &100)));
    let mut q4 = q.clone();
    for (_, p) in &mut q4 {
        *p *= 10;
    }
    assert_eq!(
        q4.into_sorted_iter().collect::<Vec<_>>(),
        [("c", 30), ("b", 20), ("a", 10)]
    );
    let mut q5 = q.clone();
    let mut drain = q5.drain();
    assert_eq!((drain.len(), drain.next()), (3, Some(("a", 1))));
    drop(drain);
    assert_eq!(q5.len(), 0);
    let mut q6 = q;
    assert_eq!(
        q6.drain().rev().collect::<Vec<_>>(),
        [("c", 3), ("b", 2), ("a", 1)]
    );
}

#[test]
fn e59_e65_retain_extract_if_pop_if() {
    let base = pq(&[("a", 1), ("b", 2), ("c", 3), ("d", 4)]);
    let mut q = base.clone();
    q.retain(|_, p| p % 2 == 0);
    assert_eq!(
        q.into_sorted_iter().collect::<Vec<_>>(),
        [("d", 4), ("b", 2)]
    );
    let mut q = base.clone();
    q.retain_mut(|i, p| {
        if *i == "a" {
            *p = 50;
        }
        *p != 3
    });
    assert_eq!(q.peek(), Some((&"a", &50)));
    let mut q = base.clone();
    assert_eq!(q.extract_if(|_, p| *p >= 3).next(), Some(("c", 3)));
    assert_eq!(
        q.into_sorted_iter().collect::<Vec<_>>(),
        [("d", 4), ("b", 2), ("a", 1)]
    );
    let mut q = base;
    assert_eq!(
        q.extract_if(|_, p| *p % 2 == 1).collect::<Vec<_>>(),
        [("a", 1), ("c", 3)]
    );
    let mut q = pq(&[("a", 1), ("b", 5)]);
    assert_eq!(
        q.pop_if(|_, p| {
            *p = 0;
            false
        }),
        None
    );
    assert_eq!(q.peek(), Some((&"a", &1)));
    assert_eq!(
        q.pop_if(|_, p| {
            *p = 77;
            true
        }),
        Some(("a", 77))
    );
    assert_eq!(q.len(), 1);
}
