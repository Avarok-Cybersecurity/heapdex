//! `DoublePriorityQueue`: any sequence of calls leaves what a plain map holds after the same calls,
//! and the least and the greatest priority are at its two ends, each time.
#![no_main]
use heapdex::DoublePriorityQueue;
use libfuzzer_sys::fuzz_target;

#[path = "../ops.rs"]
#[macro_use]
mod ops;
use ops::{popped, Crowded, Model, Op};

fuzz_target!(|input: (u8, Vec<Op>)| {
    let hasher = Crowded::new(input.0);
    let mut queue = DoublePriorityQueue::with_hasher(hasher.clone());
    let mut model = Model::new();
    for op in input.1 {
        let (least, most) = (model.values().min().copied(), model.values().max().copied());
        match op {
            Op::PopFirst => popped(&mut model, queue.pop_min(), least),
            Op::PopLast => popped(&mut model, queue.pop_max(), most),
            Op::PopFirstIf(limit) => {
                let out = queue.pop_min_if(|_, p| *p < limit);
                popped(&mut model, out, least.filter(|&p| p < limit));
            }
            Op::PopLastIf(limit) => {
                let out = queue.pop_max_if(|_, p| *p >= limit);
                popped(&mut model, out, most.filter(|&p| p >= limit));
            }
            op => step!(queue, model, hasher, op, DoublePriorityQueue),
        }
        assert_eq!(
            queue.peek_min().map(|(_, &p)| p),
            model.values().min().copied()
        );
        assert_eq!(
            queue.peek_max().map(|(_, &p)| p),
            model.values().max().copied()
        );
    }
    lookups!(queue, model);
    let up = queue.clone().into_ascending_sorted_vec();
    let down = queue.clone().into_descending_sorted_vec();
    assert_eq!((up.len(), down.len()), (model.len(), model.len()));
    assert!(up.is_sorted_by_key(|k| model[k]), "least first");
    assert!(
        down.is_sorted_by_key(|k| std::cmp::Reverse(model[k])),
        "greatest first"
    );

    // From both ends in turn until they meet.
    let mut both = queue.into_sorted_iter();
    let (mut low, mut high) = (i8::MIN, i8::MAX);
    while let Some((k, p)) = both.next() {
        assert!(low <= p && p <= high && model.remove(&k) == Some(p));
        low = p;
        if let Some((k, p)) = both.next_back() {
            assert!(low <= p && p <= high && model.remove(&k) == Some(p));
            high = p;
        }
    }
    assert!(model.is_empty());
});
