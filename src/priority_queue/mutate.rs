//! Methods of [`PriorityQueue`] that need the priority order or the item index.

use alloc::vec::Vec;
use core::hash::{BuildHasher, Hash};
use equivalent::Equivalent;

use super::iterators::{ExtractIf, IntoSortedIter, IterMut};
use super::PriorityQueue;
use crate::indexed::{Duplicate, OnPresent};

impl<I, P, H> PriorityQueue<I, P, H>
where
    P: Ord,
{
    /// Removes and returns the element with the greatest priority. O(log n).
    pub fn pop(&mut self) -> Option<(I, P)> {
        if self.core.len() == 0 {
            return None;
        }
        self.core.ensure_ordered();
        Some(self.core.remove_at(0))
    }

    /// The items from the greatest priority to the least.
    pub fn into_sorted_vec(mut self) -> Vec<I> {
        let mut items = Vec::with_capacity(self.len());
        while let Some((item, _)) = self.pop() {
            items.push(item);
        }
        items
    }

    /// An iterator that pops the elements from the greatest priority to the least.
    pub fn into_sorted_iter(self) -> IntoSortedIter<I, P, H> {
        IntoSortedIter { queue: self }
    }

    /// Mutable access to every element in iteration order. Priorities may be changed; the
    /// order is restored by the next operation that needs it.
    pub fn iter_mut(&mut self) -> IterMut<'_, I, P, H> {
        IterMut::new(&mut self.core)
    }
}

impl<I, P, H> PriorityQueue<I, P, H>
where
    P: Ord,
    I: Hash + Eq,
    H: BuildHasher,
{
    /// The priority of `item`, if present.
    pub fn get_priority<Q>(&self, item: &Q) -> Option<&P>
    where
        Q: ?Sized + Equivalent<I> + Hash,
    {
        self.core.get(item).map(|(_, priority)| priority)
    }

    /// Whether `item` is present.
    pub fn contains<Q>(&self, item: &Q) -> bool
    where
        Q: ?Sized + Equivalent<I> + Hash,
    {
        self.core.get(item).is_some()
    }

    /// The stored item equal to `item`, and its priority.
    pub fn get<Q>(&self, item: &Q) -> Option<(&I, &P)>
    where
        Q: ?Sized + Equivalent<I> + Hash,
    {
        self.core.get(item)
    }

    /// The element with the greatest priority, with mutable access to the item. Changing
    /// the item's `Hash` or `Eq` through it is a logic error.
    pub fn peek_mut(&mut self) -> Option<(&mut I, &P)> {
        if self.core.len() == 0 {
            return None;
        }
        self.core.ensure_ordered();
        Some(self.core.pair_at_mut(0))
    }

    /// The stored item equal to `item` with mutable access, and its priority.
    pub fn get_mut<Q>(&mut self, item: &Q) -> Option<(&mut I, &P)>
    where
        Q: ?Sized + Equivalent<I> + Hash,
    {
        self.core.get_mut(item)
    }

    /// Inserts `item` with `priority`. If the item is present, its stored item is kept, its
    /// priority becomes `priority` and the old priority is returned. O(log n).
    pub fn push(&mut self, item: I, priority: P) -> Option<P> {
        self.core.push(item, priority, OnPresent::Replace)
    }

    /// Inserts `item`, or raises its priority to `priority` if that is greater. Returns the
    /// old priority when it was raised, `Some(priority)` when nothing changed, `None` when
    /// the item was inserted.
    pub fn push_increase(&mut self, item: I, priority: P) -> Option<P> {
        self.core.push(item, priority, OnPresent::Increase)
    }

    /// Inserts `item`, or lowers its priority to `priority` if that is less. Returns the old
    /// priority when it was lowered, `Some(priority)` when nothing changed, `None` when the
    /// item was inserted.
    pub fn push_decrease(&mut self, item: I, priority: P) -> Option<P> {
        self.core.push(item, priority, OnPresent::Decrease)
    }

    /// Sets the priority of `item` and returns the old one; `None` (and no insertion) if the
    /// item is absent. O(log n).
    pub fn change_priority<Q>(&mut self, item: &Q, new_priority: P) -> Option<P>
    where
        Q: ?Sized + Equivalent<I> + Hash,
    {
        self.core.change_priority(item, new_priority)
    }

    /// Calls `priority_setter` on the priority of `item` and restores the order. Returns
    /// `false`, without calling it, if the item is absent.
    pub fn change_priority_by<Q, F>(&mut self, item: &Q, priority_setter: F) -> bool
    where
        Q: ?Sized + Equivalent<I> + Hash,
        F: FnOnce(&mut P),
    {
        self.core.change_priority_by(item, priority_setter)
    }

    /// Removes and returns the greatest element if `predicate` accepts it. The predicate may
    /// change the item and the priority; a priority changed on a refused element is kept.
    pub fn pop_if<F>(&mut self, predicate: F) -> Option<(I, P)>
    where
        F: FnOnce(&mut I, &mut P) -> bool,
    {
        if self.core.len() == 0 {
            return None;
        }
        self.core.ensure_ordered();
        self.core.take_at_if(0, predicate)
    }

    /// Removes `item` and returns the stored item and its priority. O(log n).
    pub fn remove<Q>(&mut self, item: &Q) -> Option<(I, P)>
    where
        Q: ?Sized + Equivalent<I> + Hash,
    {
        self.core.remove(item)
    }

    /// Keeps only the elements for which `predicate` returns true.
    pub fn retain<F>(&mut self, mut predicate: F)
    where
        F: FnMut(&I, &P) -> bool,
    {
        self.core
            .keep_where(|item, priority| predicate(item, priority));
        self.core.ensure_ordered();
    }

    /// Keeps only the elements for which `predicate` returns true. Priorities it writes are
    /// kept.
    pub fn retain_mut<F>(&mut self, mut predicate: F)
    where
        F: FnMut(&mut I, &mut P) -> bool,
    {
        self.core
            .keep_where(|item, priority| predicate(item, priority));
        self.core.ensure_ordered();
    }

    /// A lazy iterator that removes and yields the elements for which `predicate` returns
    /// true. Elements not reached before it is dropped stay in the queue.
    pub fn extract_if<F>(&mut self, predicate: F) -> ExtractIf<'_, I, P, F, H>
    where
        F: FnMut(&mut I, &mut P) -> bool,
    {
        ExtractIf::new(&mut self.core, predicate)
    }

    /// Moves every element of `other` into `self`. An item present in both keeps the copy of
    /// the longer queue, or of `self` when they are equally long.
    pub fn append(&mut self, other: &mut Self) {
        self.core.append(&mut other.core);
    }
}

impl<I: Hash + Eq, P: Ord, H: BuildHasher> PriorityQueue<I, P, H> {
    pub(crate) fn insert_all<T: IntoIterator<Item = (I, P)>>(
        &mut self,
        pairs: T,
        duplicate: Duplicate,
    ) {
        self.core.insert_all(pairs, duplicate);
    }
}
