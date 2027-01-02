//! Queues read from a file (feature `serde`): any JSON is refused or read, the last priority of a
//! repeated item counts, and what is written reads back equal.
#![no_main]
use heapdex::{DoublePriorityQueue, PriorityQueue};
use libfuzzer_sys::fuzz_target;
use std::collections::HashMap;

type Pairs = Vec<(String, i64)>;

fuzz_target!(|json: &[u8]| {
    let pairs = serde_json::from_slice::<Pairs>(json).ok();
    let single = serde_json::from_slice::<PriorityQueue<String, i64>>(json).ok();
    let double = serde_json::from_slice::<DoublePriorityQueue<String, i64>>(json).ok();
    assert_eq!(
        pairs.is_some(),
        single.is_some(),
        "read if it is a list of pairs"
    );
    assert_eq!(
        pairs.is_some(),
        double.is_some(),
        "read if it is a list of pairs"
    );
    let (Some(pairs), Some(single), Some(double)) = (pairs, single, double) else {
        return;
    };

    let wanted: HashMap<String, i64> = pairs.into_iter().collect();
    assert_eq!((single.len(), double.len()), (wanted.len(), wanted.len()));
    for (item, priority) in &wanted {
        assert_eq!(single.get_priority(item), Some(priority));
        assert_eq!(double.get_priority(item), Some(priority));
    }
    assert_eq!(single.peek().map(|(_, p)| p), wanted.values().max());
    assert_eq!(double.peek_min().map(|(_, p)| p), wanted.values().min());

    let text = serde_json::to_string(&single).expect("written");
    assert!(serde_json::from_str::<PriorityQueue<String, i64>>(&text).expect("read") == single);
    let text = serde_json::to_string(&double).expect("written");
    assert!(
        serde_json::from_str::<DoublePriorityQueue<String, i64>>(&text).expect("read") == double
    );
});
