//! One trait over every contender, so each workload is written once.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::hint::black_box;

pub type Key = u64;
pub type Prio = u64;

pub trait Queue {
    const KEYED: bool = true;
    fn new() -> Self;
    fn push(&mut self, key: Key, priority: Prio);
    /// Pops the greatest (or, for a double queue driven at its low end, the least).
    fn pop(&mut self) -> Option<(Key, Prio)>;
    fn change(&mut self, key: Key, priority: Prio);
    fn remove(&mut self, key: Key) -> Option<(Key, Prio)>;
}

macro_rules! keyed {
    ($ty:ty, $pop:ident, $change:expr, $remove:expr) => {
        impl Queue for $ty {
            fn new() -> Self {
                <$ty>::new()
            }
            fn push(&mut self, key: Key, priority: Prio) {
                <$ty>::push(self, key, priority);
            }
            fn pop(&mut self) -> Option<(Key, Prio)> {
                <$ty>::$pop(self)
            }
            fn change(&mut self, key: Key, priority: Prio) {
                let change: fn(&mut Self, Key, Prio) = $change;
                change(self, key, priority);
            }
            fn remove(&mut self, key: Key) -> Option<(Key, Prio)> {
                let remove: fn(&mut Self, Key) -> Option<(Key, Prio)> = $remove;
                remove(self, key)
            }
        }
    };
}

keyed!(heapdex::PriorityQueue<Key, Prio>, pop, |q, k, p| { black_box(q.change_priority(&k, p)); }, |q, k| q.remove(&k));
keyed!(heapdex_released::PriorityQueue<Key, Prio>, pop, |q, k, p| { black_box(q.change_priority(&k, p)); }, |q, k| q.remove(&k));
keyed!(priority_queue::PriorityQueue<Key, Prio>, pop, |q, k, p| { black_box(q.change_priority(&k, p)); }, |q, k| q.remove(&k));
keyed!(
    keyed_priority_queue::KeyedPriorityQueue<Key, Prio>,
    pop,
    |q, k, p| { let _ = black_box(q.set_priority(&k, p)); },
    |q, k| q.remove_entry(&k)
);

/// A double queue driven at its maximum.
pub struct Max<Q>(pub Q);
/// A double queue driven at its minimum.
pub struct Min<Q>(pub Q);

macro_rules! double {
    ($wrap:ident, $ty:ty, $pop:ident) => {
        impl Queue for $wrap<$ty> {
            fn new() -> Self {
                $wrap(<$ty>::new())
            }
            fn push(&mut self, key: Key, priority: Prio) {
                self.0.push(key, priority);
            }
            fn pop(&mut self) -> Option<(Key, Prio)> {
                self.0.$pop()
            }
            fn change(&mut self, key: Key, priority: Prio) {
                self.0.change_priority(&key, priority);
            }
            fn remove(&mut self, key: Key) -> Option<(Key, Prio)> {
                self.0.remove(&key)
            }
        }
    };
}

double!(Max, heapdex::DoublePriorityQueue<Key, Prio>, pop_max);
double!(Min, heapdex::DoublePriorityQueue<Key, Prio>, pop_min);
double!(Max, heapdex_released::DoublePriorityQueue<Key, Prio>, pop_max);
double!(Min, heapdex_released::DoublePriorityQueue<Key, Prio>, pop_min);
double!(Max, priority_queue::DoublePriorityQueue<Key, Prio>, pop_max);
double!(Min, priority_queue::DoublePriorityQueue<Key, Prio>, pop_min);

/// `std::collections::BinaryHeap` of `(priority, key)`: push and pop only, no keyed operations.
pub struct Std(BinaryHeap<(Prio, Key)>);
/// The same driven as a min-heap, for the double queue's low end.
pub struct StdMin(BinaryHeap<Reverse<(Prio, Key)>>);

impl Queue for Std {
    const KEYED: bool = false;
    fn new() -> Self {
        Std(BinaryHeap::new())
    }
    fn push(&mut self, key: Key, priority: Prio) {
        self.0.push((priority, key));
    }
    fn pop(&mut self) -> Option<(Key, Prio)> {
        self.0.pop().map(|(p, k)| (k, p))
    }
    fn change(&mut self, _: Key, _: Prio) {
        unreachable!("BinaryHeap has no keyed operations")
    }
    fn remove(&mut self, _: Key) -> Option<(Key, Prio)> {
        unreachable!("BinaryHeap has no keyed operations")
    }
}

impl Queue for StdMin {
    const KEYED: bool = false;
    fn new() -> Self {
        StdMin(BinaryHeap::new())
    }
    fn push(&mut self, key: Key, priority: Prio) {
        self.0.push(Reverse((priority, key)));
    }
    fn pop(&mut self) -> Option<(Key, Prio)> {
        self.0.pop().map(|Reverse((p, k))| (k, p))
    }
    fn change(&mut self, _: Key, _: Prio) {
        unreachable!("BinaryHeap has no keyed operations")
    }
    fn remove(&mut self, _: Key) -> Option<(Key, Prio)> {
        unreachable!("BinaryHeap has no keyed operations")
    }
}
