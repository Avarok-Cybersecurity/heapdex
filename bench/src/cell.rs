//! The table of contenders and the dispatch from a cell name to its workload.

use crate::queues::{Max, Min, Std, StdMin};
use crate::workloads::{self, Prepare};

pub const SAMPLES: usize = 5;


type HeapdexPq = heapdex::PriorityQueue<u64, u64>;
type ReleasedPq = heapdex_released::PriorityQueue<u64, u64>;
type TargetPq = priority_queue::PriorityQueue<u64, u64>;
type KeyedPq = keyed_priority_queue::KeyedPriorityQueue<u64, u64>;
type HeapdexDpq = heapdex::DoublePriorityQueue<u64, u64>;
type ReleasedDpq = heapdex_released::DoublePriorityQueue<u64, u64>;
type TargetDpq = priority_queue::DoublePriorityQueue<u64, u64>;

/// (family, contender, crate version) for every contender measured.
pub const CONTENDERS: &[(&str, &str, &str)] = &[
    ("pq", "heapdex", "0.1.1"),
    ("pq", "heapdex-released", "0.1.1"),
    ("pq", "priority-queue", "2.7.0"),
    ("pq", "keyed_priority_queue", "0.4.2"),
    ("pq", "std", "rustc"),
    ("dpq", "heapdex", "0.1.1"),
    ("dpq", "heapdex-released", "0.1.1"),
    ("dpq", "priority-queue", "2.7.0"),
    ("dpq", "std", "rustc"),
];

/// The double queue's workloads: the single-queue ones driven at the maximum, plus the
/// pops driven at the minimum.
pub const DPQ_WORKLOADS: [&str; 7] =
    ["push", "pop_all", "push_pop_mix", "change_priority", "remove_random", "pop_min_all", "push_pop_min_mix"];

pub fn version(contender: &str) -> &'static str {
    CONTENDERS.iter().find(|c| c.1 == contender).map_or("unknown", |c| c.2)
}

fn prepare(family: &str, contender: &str, workload: &str, n: usize) -> Option<Prepare> {
    let low = match workload {
        "pop_min_all" => Some("pop_all"),
        "push_pop_min_mix" => Some("push_pop_mix"),
        _ => None,
    };
    match (family, contender, low) {
        ("pq", "heapdex", None) => workloads::workload::<HeapdexPq>(workload, n),
        ("pq", "heapdex-released", None) => workloads::workload::<ReleasedPq>(workload, n),
        ("pq", "priority-queue", None) => workloads::workload::<TargetPq>(workload, n),
        ("pq", "keyed_priority_queue", None) => workloads::workload::<KeyedPq>(workload, n),
        ("pq", "std", None) => workloads::workload::<Std>(workload, n),
        ("dpq", "heapdex", None) => workloads::workload::<Max<HeapdexDpq>>(workload, n),
        ("dpq", "heapdex-released", None) => workloads::workload::<Max<ReleasedDpq>>(workload, n),
        ("dpq", "priority-queue", None) => workloads::workload::<Max<TargetDpq>>(workload, n),
        ("dpq", "std", None) => workloads::workload::<Std>(workload, n),
        ("dpq", "heapdex", Some(w)) => workloads::workload::<Min<HeapdexDpq>>(w, n),
        ("dpq", "heapdex-released", Some(w)) => workloads::workload::<Min<ReleasedDpq>>(w, n),
        ("dpq", "priority-queue", Some(w)) => workloads::workload::<Min<TargetDpq>>(w, n),
        ("dpq", "std", Some(w)) => workloads::workload::<StdMin>(w, n),
        _ => None,
    }
}

pub struct Job {
    prepare: Prepare,
    ops: usize,
}

impl Job {
    pub fn ops(&self) -> usize {
        self.ops
    }

    pub fn run(&self) -> std::time::Duration {
        let body = (self.prepare)();
        let start = std::time::Instant::now();
        let built = body();
        let elapsed = start.elapsed();
        drop(built);
        elapsed
    }
}

pub fn job(family: &str, contender: &str, workload: &str, n: usize) -> Option<Job> {
    let base = workload.replace("_min", "");
    prepare(family, contender, workload, n).map(|prepare| Job { prepare, ops: workloads::ops(&base, n) })
}

/// Every measurable cell as "family contender workload n", for the driver.
pub fn all_cells(sizes: &[usize]) -> Vec<String> {
    let mut out = Vec::new();
    for &(family, contender, _) in CONTENDERS {
        let names: &[&str] = if family == "dpq" { &DPQ_WORKLOADS } else { &workloads::WORKLOADS };
        for w in names {
            for &n in sizes {
                if prepare(family, contender, w, 16).is_some() {
                    out.push(format!("{family} {contender} {w} {n}"));
                }
            }
        }
    }
    out
}
