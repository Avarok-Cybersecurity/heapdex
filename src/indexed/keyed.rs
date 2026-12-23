//! Operations that find an element by item: push, change, lookup and remove.

use core::hash::{BuildHasher, Hash};
use equivalent::Equivalent;

use super::Core;
use crate::heap::Discipline;

/// How `push` treats an item that is already present.
#[derive(Clone, Copy)]
pub(crate) enum OnPresent {
    Replace,
    Increase,
    Decrease,
}

impl<I: Hash + Eq, P, H: BuildHasher, D> Core<I, P, H, D> {
    pub(crate) fn get<Q>(&self, item: &Q) -> Option<(&I, &P)>
    where
        Q: ?Sized + Equivalent<I> + Hash,
    {
        self.store.slot_of(item).map(|slot| self.pair_of_slot(slot))
    }

    pub(crate) fn get_mut<Q>(&mut self, item: &Q) -> Option<(&mut I, &P)>
    where
        Q: ?Sized + Equivalent<I> + Hash,
    {
        let slot = self.store.slot_of(item)?;
        Some((
            &mut self.store.items[slot],
            self.heap.priority_of_slot(slot),
        ))
    }
}

impl<I: Hash + Eq, P: Ord, H: BuildHasher, D: Discipline> Core<I, P, H, D> {
    pub(crate) fn push(&mut self, item: I, priority: P, rule: OnPresent) -> Option<P> {
        self.ensure_ordered();
        let hash = self.store.hash_of(&item);
        match self.store.find(hash, &item) {
            Some(slot) => {
                let index = self.heap.pos[slot];
                let old = self.heap.priority(index);
                let wanted = match rule {
                    OnPresent::Replace => true,
                    OnPresent::Increase => *old < priority,
                    OnPresent::Decrease => *old > priority,
                };
                if wanted {
                    Some(self.replace_at(index, priority))
                } else {
                    Some(priority)
                }
            }
            None => {
                self.heap.reserve(1);
                self.store.push_new(hash, item);
                let index = self.heap.push(priority);
                self.refix(index);
                None
            }
        }
    }

    pub(crate) fn change_priority<Q>(&mut self, item: &Q, priority: P) -> Option<P>
    where
        Q: ?Sized + Equivalent<I> + Hash,
    {
        self.ensure_ordered();
        let slot = self.store.slot_of(item)?;
        Some(self.replace_at(self.heap.pos[slot], priority))
    }

    pub(crate) fn change_priority_by<Q, F>(&mut self, item: &Q, setter: F) -> bool
    where
        Q: ?Sized + Equivalent<I> + Hash,
        F: FnOnce(&mut P),
    {
        self.ensure_ordered();
        let Some(slot) = self.store.slot_of(item) else {
            return false;
        };
        let index = self.heap.pos[slot];
        self.mark_unordered();
        setter(&mut self.heap.nodes[index].priority);
        self.refix(index);
        true
    }

    pub(crate) fn remove<Q>(&mut self, item: &Q) -> Option<(I, P)>
    where
        Q: ?Sized + Equivalent<I> + Hash,
    {
        self.ensure_ordered();
        let slot = self.store.slot_of(item)?;
        Some(self.remove_at(self.heap.pos[slot]))
    }

    /// Offers the pair at heap `index` to `predicate`; removes it when the predicate agrees,
    /// otherwise keeps it and repairs the order for any priority the predicate wrote.
    pub(crate) fn take_at_if<F>(&mut self, index: usize, predicate: F) -> Option<(I, P)>
    where
        F: FnOnce(&mut I, &mut P) -> bool,
    {
        self.mark_unordered();
        let node = &mut self.heap.nodes[index];
        let take = predicate(&mut self.store.items[node.slot], &mut node.priority);
        if take {
            self.unordered = None;
            Some(self.remove_at(index))
        } else {
            self.refix(index);
            None
        }
    }
}
