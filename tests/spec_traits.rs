//! Trait behaviour of both queues: bulk construction with duplicates, equality,
//! conversions, Debug shape, capacity and errors (docs/spec/03, 05, 06; rows E68–E119).

use std::collections::hash_map::DefaultHasher;
use std::hash::BuildHasherDefault;

use heapdex::{DoublePriorityQueue, PriorityQueue, TryReserveError};

type Pq = PriorityQueue<&'static str, i32>;

fn order(q: &Pq) -> Vec<(&'static str, i32)> {
    q.iter().map(|(i, p)| (*i, *p)).collect()
}

#[test]
fn e69_e75_from_vec_keeps_the_first_duplicate_and_collect_the_last() {
    let pairs = vec![("c", 1), ("a", 3), ("b", 2), ("a", 0), ("c", 9)];
    let from = Pq::from(pairs.clone());
    assert_eq!(order(&from), [("c", 1), ("a", 3), ("b", 2)]);
    let collected: Pq = pairs.clone().into_iter().collect();
    assert_eq!(order(&collected), [("c", 9), ("a", 0), ("b", 2)]);
    let mut extended = Pq::new();
    extended.extend(pairs.clone());
    assert_eq!(order(&extended), [("c", 9), ("a", 0), ("b", 2)]);
    let d = DoublePriorityQueue::<&str, i32>::from(pairs);
    assert_eq!(d.into_ascending_sorted_vec(), ["c", "b", "a"]);
}

#[test]
fn e89_e93_equality_ignores_order_and_hasher() {
    let a: Pq = [("a", 1), ("b", 2), ("c", 3)].into_iter().collect();
    let b: Pq = [("c", 3), ("a", 1), ("b", 2)].into_iter().collect();
    let c: Pq = [("a", 1), ("b", 2), ("c", 4)].into_iter().collect();
    let d: Pq = [("a", 1), ("b", 2)].into_iter().collect();
    assert!(a == b && a != c && a != d && d != a);
    let other: PriorityQueue<&str, i32, BuildHasherDefault<DefaultHasher>> =
        [("b", 2), ("c", 3), ("a", 1)].into_iter().collect();
    assert!(a == other);
}

#[test]
fn e94_e97_conversions_keep_iteration_order() {
    let q: Pq = [("a", 3), ("b", 1), ("c", 2)].into_iter().collect();
    let d = DoublePriorityQueue::from(q);
    assert_eq!(
        (d.peek_min(), d.peek_max()),
        (Some((&"b", &1)), Some((&"a", &3)))
    );
    let back = PriorityQueue::from(d);
    assert_eq!(order(&back), [("a", 3), ("b", 1), ("c", 2)]);
    let mut original = back.clone();
    original.clear();
    assert_eq!((original.len(), back.len()), (0, 3));
    assert_eq!(Pq::default().len(), 0);
}

#[test]
fn e114_e119_debug_has_the_documented_shape() {
    let q: Pq = [("a", 3)].into_iter().collect();
    assert_eq!(
        format!("{q:?}"),
        r#"PriorityQueue { store: {Index(0): ("a", 3)} }"#
    );
    assert_eq!(format!("{:?}", Pq::new()), "PriorityQueue { store: {} }");
    let d: DoublePriorityQueue<&str, i32> = [("a", 3)].into_iter().collect();
    assert_eq!(format!("{d:?}"), r#"{Index(0): ("a", 3)}"#);
}

#[test]
fn e106_e113_capacity_and_errors() {
    assert_eq!(Pq::with_capacity(0).capacity(), 0);
    assert!(Pq::with_capacity(10).capacity() >= 10);
    let mut q: Pq = [("a", 1), ("b", 2)].into_iter().collect();
    q.reserve(100);
    assert!(q.capacity() >= 102);
    q.shrink_to_fit();
    assert!(q.capacity() >= 2);
    assert_eq!(q.try_reserve(10), Ok(()));
    let error = q.try_reserve(usize::MAX).unwrap_err();
    let text =
        "memory allocation failed because the computed capacity exceeded the collection's maximum";
    assert_eq!(error.to_string(), text);
    assert!(q.try_reserve_exact(usize::MAX / 2).is_err());
    let std_error = Vec::<u8>::new().try_reserve(usize::MAX).unwrap_err();
    let wrapped = TryReserveError::from(std_error);
    assert_eq!(wrapped.to_string(), text);
    assert!(std::error::Error::source(&wrapped).is_none());
    assert!(std::panic::catch_unwind(|| Pq::new().reserve(usize::MAX)).is_err());
    // Items without a size leave the refusal to the table.
    for more in [usize::MAX, usize::MAX / 2] {
        let mut units: PriorityQueue<(), u8> = [((), 1)].into_iter().collect();
        assert!(units.try_reserve(more).is_err());
        let reserve = std::panic::AssertUnwindSafe(|| units.reserve(more));
        assert!(std::panic::catch_unwind(reserve).is_err());
        assert_eq!(units.pop(), Some(((), 1)));
    }
}

#[test]
fn with_hasher_is_const() {
    static EMPTY: PriorityQueue<u8, u8, BuildHasherDefault<DefaultHasher>> =
        PriorityQueue::with_hasher(BuildHasherDefault::new());
    assert!(EMPTY.is_empty());
}
