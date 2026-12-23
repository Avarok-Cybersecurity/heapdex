//! The README's quick start, run by CI (`cargo run --example quick_start`).

use heapdex::{DoublePriorityQueue, PriorityQueue};

fn main() {
    let mut tasks = PriorityQueue::new();
    tasks.push("write tests", 3);
    tasks.push("fix bug", 9);
    tasks.push("lunch", 5);

    tasks.change_priority("lunch", 10); // O(log n), by item
    tasks.remove("write tests"); // O(log n), by item
    assert_eq!(tasks.peek(), Some((&"lunch", &10)));
    assert_eq!(tasks.into_sorted_vec(), ["lunch", "fix bug"]);

    let mut deadlines: DoublePriorityQueue<u32, u64> =
        (1..=5).map(|id| (id, 100 * u64::from(id))).collect();
    assert_eq!(deadlines.pop_min(), Some((1, 100)));
    assert_eq!(deadlines.pop_max(), Some((5, 500)));
    println!("{} left", deadlines.len());
}
