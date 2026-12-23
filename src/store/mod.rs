//! Items in slot order, their hashes, and the hash table from hash to slot.
//!
//! A slot is an item's position in insertion order. Removing a slot moves the last item into
//! it (swap-remove). Every slot records its item's hash and the index of its table bucket, so
//! removing an item, repointing a moved slot and resizing the table never probe the table and
//! never call the user's `Hash` or `Eq`. Bucket indices change only when the table is resized
//! or rehashed, which [`Store::resized`] detects and repairs.

use alloc::vec::Vec;
use core::hash::{BuildHasher, Hash, Hasher};
use equivalent::Equivalent;
use hashbrown::HashTable;

use crate::error::TryReserveError;

#[derive(Clone, Copy)]
struct Meta {
    hash: u64,
    bucket: usize,
}

#[derive(Clone)]
pub(crate) struct Store<I, H> {
    pub(crate) items: Vec<I>,
    meta: Vec<Meta>,
    table: HashTable<usize>,
    pub(crate) hasher: H,
}

/// The table's shape before an operation that may rehash it.
#[derive(PartialEq, Eq)]
struct Shape(usize, usize);

impl<I, H> Store<I, H> {
    pub(crate) const fn with_hasher(hasher: H) -> Self {
        Self {
            items: Vec::new(),
            meta: Vec::new(),
            table: HashTable::new(),
            hasher,
        }
    }

    pub(crate) fn with_capacity_and_hasher(capacity: usize, hasher: H) -> Self {
        Self {
            items: Vec::with_capacity(capacity),
            meta: Vec::with_capacity(capacity),
            table: HashTable::with_capacity(capacity),
            hasher,
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    pub(crate) fn capacity(&self) -> usize {
        self.items
            .capacity()
            .min(self.meta.capacity())
            .min(self.table.capacity())
    }

    fn shape(&self) -> Shape {
        Shape(self.table.capacity(), self.table.num_buckets())
    }

    /// Re-reads every slot's bucket if the table was resized or rehashed since `before`.
    fn resized(&mut self, before: Shape) {
        if self.shape() == before {
            return;
        }
        for bucket in self.table.iter_buckets() {
            if let Some(&slot) = self.table.get_bucket(bucket) {
                self.meta[slot].bucket = bucket;
            }
        }
    }

    /// Removes the item in `slot`; the last item moves into `slot`. Calls no user code.
    pub(crate) fn swap_remove(&mut self, slot: usize) -> I {
        let last = self.items.len() - 1;
        if let Ok(entry) = self.table.get_bucket_entry(self.meta[slot].bucket) {
            entry.remove();
        }
        if slot != last {
            if let Some(moved) = self.table.get_bucket_mut(self.meta[last].bucket) {
                *moved = slot;
            }
        }
        self.meta.swap_remove(slot);
        self.items.swap_remove(slot)
    }

    /// Exchanges the items of two slots and repoints their table entries. Calls no user code.
    pub(crate) fn swap_slots(&mut self, a: usize, b: usize) {
        if a == b {
            return;
        }
        if let Some(slot) = self.table.get_bucket_mut(self.meta[a].bucket) {
            *slot = b;
        }
        if let Some(slot) = self.table.get_bucket_mut(self.meta[b].bucket) {
            *slot = a;
        }
        self.items.swap(a, b);
        self.meta.swap(a, b);
    }

    pub(crate) fn clear(&mut self) {
        self.table.clear();
        self.meta.clear();
        self.items.clear();
    }

    /// Empties the table and the metadata, leaving the items for the caller to take.
    pub(crate) fn forget_index(&mut self) {
        self.table.clear();
        self.meta.clear();
    }

    pub(crate) fn into_items(self) -> Vec<I> {
        self.items
    }

    pub(crate) fn reserve(&mut self, additional: usize) {
        self.items.reserve(additional);
        self.meta.reserve(additional);
        let before = self.shape();
        let meta = &self.meta;
        self.table.reserve(additional, |&s| meta[s].hash);
        self.resized(before);
    }

    pub(crate) fn reserve_exact(&mut self, additional: usize) {
        self.items.reserve_exact(additional);
        self.meta.reserve_exact(additional);
        let before = self.shape();
        let meta = &self.meta;
        self.table.reserve(additional, |&s| meta[s].hash);
        self.resized(before);
    }

    pub(crate) fn try_reserve(
        &mut self,
        additional: usize,
        exact: bool,
    ) -> Result<(), TryReserveError> {
        if exact {
            self.items.try_reserve_exact(additional)?;
            self.meta.try_reserve_exact(additional)?;
        } else {
            self.items.try_reserve(additional)?;
            self.meta.try_reserve(additional)?;
        }
        let before = self.shape();
        let meta = &self.meta;
        let result = self.table.try_reserve(additional, |&s| meta[s].hash);
        self.resized(before);
        result.map_err(TryReserveError::from_table)
    }

    pub(crate) fn shrink_to_fit(&mut self) {
        self.items.shrink_to_fit();
        self.meta.shrink_to_fit();
        let before = self.shape();
        let meta = &self.meta;
        self.table.shrink_to_fit(|&s| meta[s].hash);
        self.resized(before);
    }
}

impl<I: Hash + Eq, H: BuildHasher> Store<I, H> {
    pub(crate) fn hash_of<Q: ?Sized + Hash>(&self, value: &Q) -> u64 {
        let mut state = self.hasher.build_hasher();
        value.hash(&mut state);
        state.finish()
    }

    pub(crate) fn find<Q>(&self, hash: u64, probe: &Q) -> Option<usize>
    where
        Q: ?Sized + Equivalent<I>,
    {
        let items = &self.items;
        self.table
            .find(hash, |&s| probe.equivalent(&items[s]))
            .copied()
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
    pub(crate) fn push_new(&mut self, hash: u64, item: I) -> usize {
        let slot = self.items.len();
        self.reserve(1);
        let meta = &self.meta;
        let bucket = self
            .table
            .insert_unique(hash, slot, |&s| meta[s].hash)
            .bucket_index();
        self.meta.push(Meta { hash, bucket });
        self.items.push(item);
        slot
    }
}

#[cfg(test)]
mod tests;
