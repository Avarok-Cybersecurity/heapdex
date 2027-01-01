//! Items in slot order, where each is filed, and the table from hash to slot.
//!
//! A slot is an item's position in insertion order. Removing a slot moves the last item into
//! it (swap-remove). Every slot records its item's hash and bucket, so removing an item,
//! repointing a moved slot and resizing the table never call the user's `Hash` or `Eq`.

use alloc::vec::Vec;
use core::hash::{BuildHasher, Hash, Hasher};

use crate::error::TryReserveError;
use crate::index::{spread, Filed, Index};
use crate::Equivalent;

#[derive(Clone)]
pub(crate) struct Store<I, H> {
    pub(crate) items: Vec<I>,
    filed: Vec<Filed>,
    index: Index,
    pub(crate) hasher: H,
}

impl<I, H> Store<I, H> {
    pub(crate) const fn with_hasher(hasher: H) -> Self {
        Self {
            items: Vec::new(),
            filed: Vec::new(),
            index: Index::new(),
            hasher,
        }
    }

    pub(crate) fn with_capacity_and_hasher(capacity: usize, hasher: H) -> Self {
        Self {
            items: Vec::with_capacity(capacity),
            filed: Vec::with_capacity(capacity),
            index: Index::with_capacity(capacity),
            hasher,
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    pub(crate) fn capacity(&self) -> usize {
        self.items
            .capacity()
            .min(self.filed.capacity())
            .min(self.index.capacity())
    }

    /// Removes the item in `slot`; the last item moves into `slot`. Calls no user code.
    pub(crate) fn swap_remove(&mut self, slot: usize) -> I {
        let last = self.items.len() - 1;
        self.index.remove(self.filed[slot]);
        if slot != last {
            self.index.repoint(self.filed[last], slot);
        }
        self.filed.swap_remove(slot);
        self.items.swap_remove(slot)
    }

    /// Exchanges the items of two slots and repoints their table entries. Calls no user code.
    pub(crate) fn swap_slots(&mut self, a: usize, b: usize) {
        if a == b {
            return;
        }
        self.index.repoint(self.filed[a], b);
        self.index.repoint(self.filed[b], a);
        self.items.swap(a, b);
        self.filed.swap(a, b);
    }

    pub(crate) fn clear(&mut self) {
        self.index.clear();
        self.filed.clear();
        self.items.clear();
    }

    /// Empties the table and its records, leaving the items for the caller to take.
    pub(crate) fn forget_index(&mut self) {
        self.index.clear();
        self.filed.clear();
    }

    pub(crate) fn into_items(self) -> Vec<I> {
        self.items
    }

    pub(crate) fn reserve(&mut self, additional: usize) {
        self.items.reserve(additional);
        self.index.reserve(&mut self.filed, additional);
        self.filed.reserve(additional);
    }

    pub(crate) fn reserve_exact(&mut self, additional: usize) {
        self.items.reserve_exact(additional);
        self.index.reserve(&mut self.filed, additional);
        self.filed.reserve_exact(additional);
    }

    pub(crate) fn try_reserve(
        &mut self,
        additional: usize,
        exact: bool,
    ) -> Result<(), TryReserveError> {
        if exact {
            self.items.try_reserve_exact(additional)?;
            self.filed.try_reserve_exact(additional)?;
        } else {
            self.items.try_reserve(additional)?;
            self.filed.try_reserve(additional)?;
        }
        self.index.try_reserve(&mut self.filed, additional)
    }

    pub(crate) fn shrink_to_fit(&mut self) {
        self.items.shrink_to_fit();
        self.filed.shrink_to_fit();
        self.index.shrink_to_fit(&mut self.filed);
    }
}

impl<I: Hash + Eq, H: BuildHasher> Store<I, H> {
    pub(crate) fn hash_of<Q: ?Sized + Hash>(&self, value: &Q) -> u32 {
        let mut state = self.hasher.build_hasher();
        value.hash(&mut state);
        spread(state.finish())
    }

    pub(crate) fn find<Q>(&self, hash: u32, probe: &Q) -> Option<usize>
    where
        Q: ?Sized + Equivalent<I>,
    {
        let items = &self.items;
        self.index.find(hash, |slot| probe.equivalent(&items[slot]))
    }

    pub(crate) fn slot_of<Q>(&self, probe: &Q) -> Option<usize>
    where
        Q: ?Sized + Equivalent<I> + Hash,
    {
        if self.items.is_empty() {
            return None;
        }
        self.find(self.hash_of(probe), probe)
    }

    /// Appends an item known to be absent, under its precomputed hash; returns its slot.
    pub(crate) fn push_new(&mut self, hash: u32, item: I) -> usize {
        let slot = self.items.len();
        self.reserve(1);
        self.filed.push(self.index.insert(hash, slot));
        self.items.push(item);
        slot
    }
}

#[cfg(test)]
mod tests;
