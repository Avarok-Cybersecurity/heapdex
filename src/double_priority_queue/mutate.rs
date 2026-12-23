//! Methods of [`DoublePriorityQueue`] that need the priority order or the item index.

use alloc::vec::Vec;
use core::hash::{BuildHasher, Hash};
use equivalent::Equivalent;

use super::iterators::ExtractIf;
use super::DoublePriorityQueue;
use crate::heap::MinMax;
use crate::indexed::{Duplicate, OnPresent};

impl<I, P, H> DoublePriorityQueue<I, P, H>
where
    H: BuildHasher,
{
    /// The element with the least priority, with mutable access to the item. Changing the
    /// item's `Hash` or `Eq` through it is a logic error.
    pub fn peek_min_mut(&mut self) -> Option<(&mut I, &P)> {
        let index = self.core.min_index()?;
        Some(self.core.pair_at_mut(index))
    }
}

impl<I, P, H> DoublePriorityQueue<I, P, H>
where
    P: Ord,
    H: BuildHasher,
{
    /// The element with the greatest priority, with mutable access to the item. Changing
    /// the item's `Hash` or `Eq` through it is a logic error.
    pub fn peek_max_mut(&mut self) -> Option<(&mut I, &P)> {
        self.core.ensure_ordered();
        let index = MinMax::max_index(&self.core.heap)?;
        Some(self.core.pair_at_mut(index))
    }
}

impl<I, P, H> DoublePriorityQueue<I, P, H>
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

    /// Removes and returns the least element if `f` accepts it. `f` may change the item and
    /// the priority; a priority changed on a refused element is kept.
    pub fn pop_min_if<F>(&mut self, f: F) -> Option<(I, P)>
    where
        F: FnOnce(&mut I, &mut P) -> bool,
    {
        self.core.ensure_ordered();
        let index = self.core.min_index()?;
        self.core.take_at_if(index, f)
    }

    /// Removes and returns the greatest element if `f` accepts it. `f` may change the item
    /// and the priority; a priority changed on a refused element is kept.
    pub fn pop_max_if<F>(&mut self, f: F) -> Option<(I, P)>
    where
        F: FnOnce(&mut I, &mut P) -> bool,
    {
        self.core.ensure_ordered();
        let index = MinMax::max_index(&self.core.heap)?;
        self.core.take_at_if(index, f)
    }

    /// Removes every element.
    pub fn clear(&mut self) {
        self.core.clear();
    }

    /// The items, in iteration order; priorities are dropped.
    pub fn into_vec(self) -> Vec<I> {
        self.core.into_items()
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

impl<I: Hash + Eq, P: Ord, H: BuildHasher> DoublePriorityQueue<I, P, H> {
    pub(crate) fn insert_all<T: IntoIterator<Item = (I, P)>>(
        &mut self,
        pairs: T,
        duplicate: Duplicate,
    ) {
        self.core.insert_all(pairs, duplicate);
    }
}
