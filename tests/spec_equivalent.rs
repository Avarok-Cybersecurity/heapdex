//! Lookups through a probe type of the user's own (rows E98, E99 of docs/spec). The trait is
//! heapdex's own or, with the feature `equivalent`, that of the crate of that name; the same
//! code compiles with both.

use heapdex::{DoublePriorityQueue, Equivalent, PriorityQueue};

#[derive(Hash)]
struct Pair<'a>(&'a str, u32);

impl Equivalent<(String, u32)> for Pair<'_> {
    fn equivalent(&self, key: &(String, u32)) -> bool {
        self.0 == key.0 && self.1 == key.1
    }
}

#[test]
fn a_probe_type_finds_changes_and_removes() {
    let pairs = vec![((String::from("a"), 1), 10), ((String::from("b"), 2), 20)];
    let mut q: PriorityQueue<_, _> = pairs.clone().into();
    let d: DoublePriorityQueue<_, _> = pairs.into();
    assert_eq!(q.get_priority(&Pair("a", 1)), Some(&10));
    assert_eq!(q.change_priority(&Pair("a", 1), 30), Some(10));
    assert_eq!(q.remove(&Pair("b", 2)), Some(((String::from("b"), 2), 20)));
    assert!(!q.contains(&Pair("b", 2)));
    assert_eq!(d.get_priority(&Pair("b", 2)), Some(&20));
    assert!(d.contains(&Pair("a", 1)) && !d.contains(&Pair("a", 2)));
}

#[test]
fn borrowed_forms_need_no_implementation() {
    let mut q = PriorityQueue::new();
    q.push(String::from("a"), 1);
    assert_eq!(q.get_priority("a"), Some(&1));
    let mut v = PriorityQueue::new();
    v.push(vec![1u8, 2], 1);
    assert_eq!(v.remove(&[1u8, 2][..]), Some((vec![1, 2], 1)));
}

/// What code written for priority-queue has: an import from the crate `equivalent`.
#[cfg(feature = "equivalent")]
#[test]
fn the_crates_trait_is_the_same_trait() {
    struct Loud(&'static str);
    impl std::hash::Hash for Loud {
        fn hash<S: std::hash::Hasher>(&self, state: &mut S) {
            self.0.to_lowercase().hash(state);
        }
    }
    impl equivalent::Equivalent<String> for Loud {
        fn equivalent(&self, key: &String) -> bool {
            self.0.to_lowercase() == *key
        }
    }
    let mut q = PriorityQueue::new();
    q.push(String::from("a"), 1);
    assert_eq!(q.get_priority(&Loud("A")), Some(&1));
}
