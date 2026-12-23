//! A 4-ary max-heap: the parent of node `i` is `(i - 1) / 4`, its children `4i + 1 ..= 4i + 4`.

use super::{Discipline, Heap};

const ARITY: usize = 4;

pub(crate) struct Max4;

impl Discipline for Max4 {
    fn fix<P: Ord>(heap: &mut Heap<P>, index: usize) {
        if index > 0 && heap.priority(index) > heap.priority((index - 1) / ARITY) {
            sift_up(heap, index);
        } else {
            sift_down(heap, index);
        }
    }

    fn build<P: Ord>(heap: &mut Heap<P>) {
        let len = heap.len();
        if len < 2 {
            return;
        }
        for index in (0..=(len - 2) / ARITY).rev() {
            sift_down(heap, index);
        }
    }
}

fn sift_up<P: Ord>(heap: &mut Heap<P>, mut index: usize) {
    while index > 0 {
        let parent = (index - 1) / ARITY;
        if heap.priority(index) <= heap.priority(parent) {
            break;
        }
        heap.swap(index, parent);
        index = parent;
    }
}

fn sift_down<P: Ord>(heap: &mut Heap<P>, mut index: usize) {
    let len = heap.len();
    loop {
        let first = ARITY * index + 1;
        if first >= len {
            break;
        }
        let end = if len - first < ARITY {
            len
        } else {
            first + ARITY
        };
        let mut best = first;
        for child in first + 1..end {
            if heap.priority(child) > heap.priority(best) {
                best = child;
            }
        }
        if heap.priority(best) <= heap.priority(index) {
            break;
        }
        heap.swap(index, best);
        index = best;
    }
}
