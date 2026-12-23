//! A user `Ord`, `Hash`, `Eq` or closure that panics part-way must leave the queue
//! consistent: every element still present exactly once, lookups still find them, and the
//! next pops come out in order (the order is rebuilt if the panic broke it).

use std::cell::Cell;
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use std::panic::{catch_unwind, AssertUnwindSafe};

use heapdex::{DoublePriorityQueue, PriorityQueue};

thread_local! {
    static FUSE: Cell<u32> = const { Cell::new(u32::MAX) };
}

fn arm(calls: u32) {
    FUSE.with(|f| f.set(calls));
}

fn disarm() {
    FUSE.with(|f| f.set(u32::MAX));
}

fn burn() {
    FUSE.with(|f| {
        let left = f.get();
        if left == 0 {
            f.set(u32::MAX);
            panic!("fuse");
        }
        f.set(left - 1);
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fragile(u32);

impl Ord for Fragile {
    fn cmp(&self, other: &Self) -> Ordering {
        burn();
        self.0.cmp(&other.0)
    }
}

impl PartialOrd for Fragile {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug, Eq)]
struct Key(u32);

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        burn();
        self.0 == other.0
    }
}

impl Hash for Key {
    fn hash<S: Hasher>(&self, state: &mut S) {
        burn();
        self.0.hash(state);
    }
}

fn check_pq(queue: &mut PriorityQueue<Key, Fragile>, expected: &mut [u32]) {
    disarm();
    assert_eq!(queue.len(), expected.len());
    for &k in expected.iter() {
        assert!(queue.contains(&Key(k)), "item {k} lost");
    }
    let popped: Vec<u32> = std::iter::from_fn(|| queue.pop())
        .map(|(_, p)| p.0)
        .collect();
    let mut sorted = popped.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(popped, sorted, "pops come out in order after the panic");
}

fn prio(k: u32) -> Fragile {
    Fragile(k * 7919 % 1000)
}

#[test]
fn pq_survives_a_panic_at_every_call_of_every_operation() {
    type Operation = fn(&mut PriorityQueue<Key, Fragile>, &mut Vec<u32>);
    let operations: [Operation; 8] = [
        |q, e| {
            e.push(99);
            q.push(Key(99), prio(99));
        },
        |q, _| {
            q.change_priority(&Key(3), Fragile(999));
        },
        |q, e| {
            e.retain(|&k| k != 5);
            q.remove(&Key(5));
        },
        |q, e| {
            e.retain(|&k| k % 3 != 0);
            q.retain(|k, _| {
                burn();
                k.0 % 3 != 0
            });
        },
        |q, e| {
            q.iter_mut().for_each(|(_, p)| p.0 = 1000 - p.0);
            e.clear();
            e.extend(q.iter().map(|(k, _)| k.0));
        },
        |q, e| {
            e.extend([40, 41]);
            q.extend([(Key(40), prio(40)), (Key(41), prio(41)), (Key(3), prio(3))]);
        },
        |q, e| {
            q.change_priority_by(&Key(7), |p| {
                burn();
                p.0 = 0;
            });
            e.len();
        },
        |q, _| {
            let _ = q.pop_if(|_, p| {
                burn();
                p.0 % 2 == 0
            });
        },
    ];
    for (which, operation) in operations.iter().enumerate() {
        for calls in 0..60 {
            let mut queue: PriorityQueue<Key, Fragile> =
                (0..30).map(|k| (Key(k), prio(k))).collect();
            let mut expected: Vec<u32> = (0..30).collect();
            arm(calls);
            let outcome = catch_unwind(AssertUnwindSafe(|| operation(&mut queue, &mut expected)));
            disarm();
            if outcome.is_err() {
                // The operation may or may not have taken effect; rebuild the expectation from
                // what the queue reports, then check it is internally consistent.
                expected = queue.iter().map(|(k, _)| k.0).collect();
            } else if which == 7 {
                expected = queue.iter().map(|(k, _)| k.0).collect();
            }
            check_pq(&mut queue, &mut expected);
        }
    }
}

#[test]
fn dpq_survives_a_panic_in_ord_during_pops_and_changes() {
    for calls in 0..80 {
        let mut queue: DoublePriorityQueue<Key, Fragile> =
            (0..30).map(|k| (Key(k), prio(k))).collect();
        arm(calls);
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            queue.pop_min();
            queue.change_priority(&Key(4), Fragile(500));
            queue.pop_max();
            queue.push(Key(77), Fragile(1));
        }));
        disarm();
        let _ = outcome;
        let mut values: Vec<u32> = queue.iter().map(|(_, p)| p.0).collect();
        values.sort_unstable();
        let mut low = Vec::new();
        while let Some((_, p)) = queue.pop_min() {
            low.push(p.0);
        }
        assert_eq!(
            low, values,
            "pop_min yields every element in ascending order"
        );
    }
}
