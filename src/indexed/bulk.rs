//! Bulk construction, extension, merging and filtering. Elements are added without
//! repairing the order one by one; the order is rebuilt once at the end (O(n)).

use core::hash::{BuildHasher, Hash};

use super::Core;
use crate::heap::Discipline;

/// What to do with a pair whose item is already present.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Duplicate {
    /// Keep the element as it is (`From<Vec>`).
    KeepFirst,
    /// Replace the stored item and its priority (`FromIterator`).
    TakeLast,
    /// Keep the stored item, take the new priority (`push`, `extend`).
    TakePriority,
}

impl<I: Hash + Eq, P: Ord, H: BuildHasher, D: Discipline> Core<I, P, H, D> {
    /// Adds every pair, then restores the order. A panic in the middle leaves the queue
    /// consistent and marked for a rebuild.
    pub(crate) fn insert_all<T: IntoIterator<Item = (I, P)>>(
        &mut self,
        pairs: T,
        duplicate: Duplicate,
    ) {
        let pairs = pairs.into_iter();
        self.ensure_ordered();
        if pairs.size_hint().0 < self.len() / 8 {
            for (item, priority) in pairs {
                self.insert_one(item, priority, duplicate, true);
            }
            return;
        }
        self.reserve(pairs.size_hint().0);
        self.mark_unordered();
        for (item, priority) in pairs {
            self.insert_one(item, priority, duplicate, false);
        }
        self.ensure_ordered();
    }

    fn insert_one(&mut self, item: I, priority: P, duplicate: Duplicate, fix: bool) {
        let hash = self.store.hash_of(&item);
        match self.store.find(hash, &item) {
            Some(slot) => {
                if duplicate == Duplicate::KeepFirst {
                    return;
                }
                let index = self.heap.pos[slot];
                if duplicate == Duplicate::TakeLast {
                    self.store.items[slot] = item;
                }
                self.heap.nodes[index].priority = priority;
                if fix {
                    self.refix(index);
                }
            }
            None => {
                self.heap.reserve(1);
                self.store.push_new(hash, item);
                let index = self.heap.push(priority);
                if fix {
                    self.refix(index);
                }
            }
        }
    }

    /// Moves every element of `other` into `self`. The longer queue (`self` when the lengths
    /// are equal) is the base: its elements, copies and order come first, followed by the
    /// other queue's items the base does not hold, in that queue's order.
    pub(crate) fn append(&mut self, other: &mut Self) {
        if other.len() > self.len() {
            let (items, nodes) = self.drain_parts();
            let mine: alloc::vec::Vec<(I, P)> =
                items.zip(nodes.map(|node| node.priority)).collect();
            let (items, nodes) = other.drain_parts();
            self.insert_all(
                items.zip(nodes.map(|node| node.priority)),
                Duplicate::KeepFirst,
            );
            self.insert_all(mine, Duplicate::KeepFirst);
        } else {
            let (items, nodes) = other.drain_parts();
            self.insert_all(
                items.zip(nodes.map(|node| node.priority)),
                Duplicate::KeepFirst,
            );
        }
    }
}

impl<I, P: Ord, H, D: Discipline> Core<I, P, H, D> {
    /// Visits every element in slot order and keeps those for which `keep` returns true, in
    /// their relative order. Each step is a complete swap, so a panic in `keep` leaves the
    /// queue consistent; the order is rebuilt by the next operation that needs it.
    pub(crate) fn keep_where<F: FnMut(&mut I, &mut P) -> bool>(&mut self, mut keep: F) {
        self.begin_extract();
        let mut kept = 0;
        for slot in 0..self.len() {
            if keep(
                &mut self.store.items[slot],
                &mut self.heap.nodes[slot].priority,
            ) {
                self.store.swap_slots(kept, slot);
                self.heap.swap_aligned(kept, slot);
                kept += 1;
            }
        }
        while self.len() > kept {
            let last = self.len() - 1;
            drop(self.heap.swap_remove_aligned(last));
            drop(self.store.swap_remove(last));
        }
    }

    /// Aligns the heap with the slots for [`Core::extract_next`] and marks the order broken.
    pub(crate) fn begin_extract(&mut self) {
        self.heap.align();
        self.mark_unordered();
    }

    /// From slot `*cursor` on, finds the next element for which `predicate` returns true,
    /// removes and returns it. Requires [`Core::begin_extract`] first.
    pub(crate) fn extract_next<F>(
        &mut self,
        cursor: &mut usize,
        predicate: &mut F,
    ) -> Option<(I, P)>
    where
        F: FnMut(&mut I, &mut P) -> bool,
    {
        while *cursor < self.len() {
            let slot = *cursor;
            if predicate(
                &mut self.store.items[slot],
                &mut self.heap.nodes[slot].priority,
            ) {
                let priority = self.heap.swap_remove_aligned(slot);
                return Some((self.store.swap_remove(slot), priority));
            }
            *cursor += 1;
        }
        None
    }
}
