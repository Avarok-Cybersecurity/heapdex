//! The workloads. Setup (building a full queue, drawing keys) happens before the clock
//! starts; the timed body returns what it built so dropping it is not timed either.

use std::any::Any;
use std::hint::black_box;

use crate::queues::{Key, Prio, Queue};

pub const WORKLOADS: [&str; 5] = ["push", "pop_all", "push_pop_mix", "change_priority", "remove_random"];

pub type Body = Box<dyn FnOnce() -> Box<dyn Any>>;
pub type Prepare = Box<dyn Fn() -> Body>;

/// A fixed-seed xorshift generator, so every contender sees the same numbers.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn priorities(n: usize, seed: u64) -> Vec<Prio> {
    let mut rng = Rng(seed);
    (0..n).map(|_| rng.next()).collect()
}

fn full<Q: Queue>(n: usize) -> Q {
    let mut q = Q::new();
    for (k, p) in priorities(n, 42).into_iter().enumerate() {
        q.push(k as Key, p);
    }
    q
}

/// How many operations a run of `workload` at size `n` performs.
pub fn ops(workload: &str, n: usize) -> usize {
    if workload == "push_pop_mix" {
        2 * n
    } else {
        n
    }
}

pub fn workload<Q: Queue + 'static>(workload: &str, n: usize) -> Option<Prepare> {
    let keyed_only = matches!(workload, "change_priority" | "remove_random");
    if keyed_only && !Q::KEYED {
        return None;
    }
    let prepare: Prepare = match workload {
        "push" => Box::new(move || {
            let prios = priorities(n, 42);
            Box::new(move || {
                let mut q = Q::new();
                for (k, &p) in prios.iter().enumerate() {
                    q.push(k as Key, p);
                }
                Box::new(q) as Box<dyn Any>
            })
        }),
        "pop_all" => Box::new(move || {
            let mut q = full::<Q>(n);
            Box::new(move || {
                while let Some(top) = q.pop() {
                    black_box(top);
                }
                Box::new(q) as Box<dyn Any>
            })
        }),
        "push_pop_mix" => Box::new(move || {
            let mut q = full::<Q>(n);
            let prios = priorities(n, 7);
            Box::new(move || {
                for (i, &p) in prios.iter().enumerate() {
                    q.push((n + i) as Key, p);
                    black_box(q.pop());
                }
                Box::new(q) as Box<dyn Any>
            })
        }),
        "change_priority" => Box::new(move || {
            let mut q = full::<Q>(n);
            let mut rng = Rng(99);
            let changes: Vec<(Key, Prio)> = (0..n).map(|_| (rng.next() % n as u64, rng.next())).collect();
            Box::new(move || {
                for &(k, p) in &changes {
                    q.change(k, p);
                }
                Box::new(q) as Box<dyn Any>
            })
        }),
        "remove_random" => Box::new(move || {
            let mut q = full::<Q>(n);
            let mut keys: Vec<Key> = (0..n as Key).collect();
            let mut rng = Rng(5);
            for i in (1..keys.len()).rev() {
                keys.swap(i, (rng.next() % (i as u64 + 1)) as usize);
            }
            Box::new(move || {
                for k in keys {
                    black_box(q.remove(k));
                }
                Box::new(q) as Box<dyn Any>
            })
        }),
        _ => return None,
    };
    Some(prepare)
}
