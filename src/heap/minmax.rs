//! A min-max heap (Atkinson, Sack, Santoro and Strothotte, 1986): nodes on even depths are
//! no greater than their descendants, nodes on odd depths no smaller. The minimum is the root,
//! the maximum the greater of the root's children.

use core::cmp::Ordering;

use super::{Discipline, Heap};

pub(crate) struct MinMax;

fn parent(index: usize) -> usize {
    (index - 1) / 2
}

fn on_min_level(index: usize) -> bool {
    let depth = usize::BITS - 1 - (index + 1).leading_zeros();
    depth % 2 == 0
}

/// `Less` for a min level (the node must not exceed what is below it), `Greater` for a max level.
fn level_order(index: usize) -> Ordering {
    if on_min_level(index) {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

impl MinMax {
    /// The index of the greatest node, if any.
    pub(crate) fn max_index<P: Ord>(heap: &Heap<P>) -> Option<usize> {
        match heap.len() {
            0 => None,
            1 => Some(0),
            2 => Some(1),
            _ if heap.priority(2) > heap.priority(1) => Some(2),
            _ => Some(1),
        }
    }
}

impl Discipline for MinMax {
    fn fix<P: Ord>(heap: &mut Heap<P>, index: usize) {
        if index > 0 {
            let up = parent(index);
            let own = level_order(index);
            if heap.priority(index).cmp(heap.priority(up)) == own.reverse() {
                heap.swap(index, up);
                bubble_up(heap, up, own.reverse());
                trickle_down(heap, index, own);
                return;
            }
            if bubble_up(heap, index, own) {
                return;
            }
        }
        trickle_down(heap, index, level_order(index));
    }

    fn build<P: Ord>(heap: &mut Heap<P>) {
        let len = heap.len();
        if len < 2 {
            return;
        }
        for index in (0..=(len - 2) / 2).rev() {
            trickle_down(heap, index, level_order(index));
        }
    }
}

/// Moves the node at `index` up along same-type grandparents while it is strictly more
/// extreme (in direction `order`) than them. Returns whether it moved.
fn bubble_up<P: Ord>(heap: &mut Heap<P>, mut index: usize, order: Ordering) -> bool {
    let start = index;
    while index > 2 {
        let grand = parent(parent(index));
        if heap.priority(index).cmp(heap.priority(grand)) != order {
            break;
        }
        heap.swap(index, grand);
        index = grand;
    }
    index != start
}

/// Restores the order below `index`, a node on a level of type `order`.
fn trickle_down<P: Ord>(heap: &mut Heap<P>, mut index: usize, order: Ordering) {
    let len = heap.len();
    loop {
        let first_child = 2 * index + 1;
        if first_child >= len {
            return;
        }
        let first_grand = 4 * index + 3;
        let best = if first_grand + 3 < len {
            // Both children have children, so each child is beaten by one of its own: the
            // most extreme descendant is a grandchild.
            let left = more(heap, first_grand, first_grand + 1, order);
            let right = more(heap, first_grand + 2, first_grand + 3, order);
            more(heap, left, right, order)
        } else {
            let mut best = first_child;
            for candidate in [
                first_child + 1,
                first_grand,
                first_grand + 1,
                first_grand + 2,
            ] {
                if candidate < len && heap.priority(candidate).cmp(heap.priority(best)) == order {
                    best = candidate;
                }
            }
            best
        };
        if heap.priority(best).cmp(heap.priority(index)) != order {
            return;
        }
        heap.swap(index, best);
        if best < first_grand {
            return;
        }
        let up = parent(best);
        if heap.priority(best).cmp(heap.priority(up)) == order.reverse() {
            heap.swap(best, up);
        }
        index = best;
    }
}

/// Whichever of `a` and `b` is more extreme in direction `order`; `a` on a tie.
fn more<P: Ord>(heap: &Heap<P>, a: usize, b: usize, order: Ordering) -> usize {
    if heap.priority(b).cmp(heap.priority(a)) == order {
        b
    } else {
        a
    }
}
