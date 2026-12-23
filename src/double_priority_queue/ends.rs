//! [`DoublePriorityQueue`] methods that need only the priority order: both ends, sorted
//! output and mutable iteration.

use alloc::vec::Vec;

use super::iterators::{IntoSortedIter, IterMut};
use super::DoublePriorityQueue;
use crate::heap::MinMax;

impl<I, P, H> DoublePriorityQueue<I, P, H>
where
    P: Ord,
{
    /// Mutable access to every element in iteration order. Priorities may be changed; the
    /// order is restored by the next operation that needs it.
    pub fn iter_mut(&mut self) -> IterMut<'_, I, P, H> {
        IterMut::new(&mut self.core)
    }

    /// The element with the greatest priority, without removing it. O(1).
    pub fn peek_max(&self) -> Option<(&I, &P)> {
        Some(
            self.core
                .pair_at(self.core.max_index_with(MinMax::max_index)?),
        )
    }

    /// Removes and returns the element with the least priority. O(log n).
    pub fn pop_min(&mut self) -> Option<(I, P)> {
        self.core.ensure_ordered();
        let index = self.core.min_index()?;
        Some(self.core.remove_at(index))
    }

    /// Removes and returns the element with the greatest priority. O(log n).
    pub fn pop_max(&mut self) -> Option<(I, P)> {
        self.core.ensure_ordered();
        let index = MinMax::max_index(&self.core.heap)?;
        Some(self.core.remove_at(index))
    }

    /// The items from the least priority to the greatest.
    pub fn into_ascending_sorted_vec(mut self) -> Vec<I> {
        let mut items = Vec::with_capacity(self.len());
        while let Some((item, _)) = self.pop_min() {
            items.push(item);
        }
        items
    }

    /// The items from the greatest priority to the least.
    pub fn into_descending_sorted_vec(mut self) -> Vec<I> {
        let mut items = Vec::with_capacity(self.len());
        while let Some((item, _)) = self.pop_max() {
            items.push(item);
        }
        items
    }

    /// An iterator that pops from the least priority up; `next_back` pops the greatest.
    pub fn into_sorted_iter(self) -> IntoSortedIter<I, P, H> {
        IntoSortedIter { queue: self }
    }
}
