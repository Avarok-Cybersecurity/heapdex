//! `PriorityQueue`: any sequence of calls leaves what a plain map holds after the same calls, and the
//! greatest priority comes first, each time.
#![no_main]
use heapdex::PriorityQueue;
use libfuzzer_sys::fuzz_target;

#[path = "../ops.rs"]
#[macro_use]
mod ops;
use ops::{popped, Crowded, Model, Op};

fuzz_target!(|input: (u8, Vec<Op>)| {
    let hasher = Crowded::new(input.0);
    let mut queue = PriorityQueue::with_hasher(hasher.clone());
    let mut model = Model::new();
    for op in input.1 {
        let most = model.values().max().copied();
        match op {
            Op::PopFirst | Op::PopLast => popped(&mut model, queue.pop(), most),
            Op::PopFirstIf(limit) | Op::PopLastIf(limit) => {
                let out = queue.pop_if(|_, p| *p >= limit);
                popped(&mut model, out, most.filter(|&p| p >= limit));
            }
            op => step!(queue, model, hasher, op, PriorityQueue),
        }
        assert_eq!(queue.peek().map(|(_, &p)| p), model.values().max().copied());
    }
    lookups!(queue, model);
    let order: Vec<u8> = queue.clone().into_sorted_vec();
    assert_eq!(order.len(), model.len());
    assert!(
        order.is_sorted_by_key(|k| std::cmp::Reverse(model[k])),
        "greatest first"
    );
    assert!(
        queue.into_sorted_iter().map(|(k, _)| k).eq(order),
        "both ways the same"
    );
});
