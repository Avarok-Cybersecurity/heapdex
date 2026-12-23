//! The indexed queue shared by both public types, generic over the heap discipline.

use core::marker::PhantomData;

use crate::error::TryReserveError;
use crate::heap::{Discipline, Heap, Scans};
use crate::store::Store;

mod bulk;
mod keyed;
mod parts;

pub(crate) use bulk::Duplicate;
pub(crate) use keyed::OnPresent;
pub(crate) use parts::Parts;

pub(crate) struct Core<I, P, H, D> {
    pub(crate) store: Store<I, H>,
    pub(crate) heap: Heap<P>,
    /// `Some` while the heap order may be broken (after `iter_mut`, `extract_if`, a bulk insert
    /// or a caught panic in a user comparison). The next operation that relies on the order
    /// rebuilds it first; until then the scans find the ends in O(n).
    pub(crate) unordered: Option<Scans<P>>,
    discipline: PhantomData<fn() -> D>,
}

impl<I: Clone, P: Clone, H: Clone, D> Clone for Core<I, P, H, D> {
    fn clone(&self) -> Self {
        Self {
            store: self.store.clone(),
            heap: self.heap.clone(),
            unordered: self.unordered,
            discipline: PhantomData,
        }
    }
}

impl<I, P, H, D> Core<I, P, H, D> {
    pub(crate) const fn with_hasher(hasher: H) -> Self {
        Self {
            store: Store::with_hasher(hasher),
            heap: Heap::new(),
            unordered: None,
            discipline: PhantomData,
        }
    }

    pub(crate) fn with_capacity_and_hasher(capacity: usize, hasher: H) -> Self {
        Self {
            store: Store::with_capacity_and_hasher(capacity, hasher),
            heap: Heap::with_capacity(capacity),
            unordered: None,
            discipline: PhantomData,
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.store.len()
    }

    pub(crate) fn capacity(&self) -> usize {
        self.store.capacity().min(self.heap.capacity())
    }

    pub(crate) fn reserve(&mut self, additional: usize) {
        self.store.reserve(additional);
        self.heap.nodes.reserve(additional);
        self.heap.pos.reserve(additional);
    }

    pub(crate) fn reserve_exact(&mut self, additional: usize) {
        self.store.reserve_exact(additional);
        self.heap.nodes.reserve_exact(additional);
        self.heap.pos.reserve_exact(additional);
    }

    pub(crate) fn try_reserve(
        &mut self,
        additional: usize,
        exact: bool,
    ) -> Result<(), TryReserveError> {
        self.store.try_reserve(additional, exact)?;
        if exact {
            self.heap.nodes.try_reserve_exact(additional)?;
            self.heap.pos.try_reserve_exact(additional)?;
        } else {
            self.heap.nodes.try_reserve(additional)?;
            self.heap.pos.try_reserve(additional)?;
        }
        Ok(())
    }

    pub(crate) fn shrink_to_fit(&mut self) {
        self.store.shrink_to_fit();
        self.heap.nodes.shrink_to_fit();
        self.heap.pos.shrink_to_fit();
    }

    pub(crate) fn clear(&mut self) {
        self.store.clear();
        self.heap.clear();
        self.unordered = None;
    }

    /// The pair stored in heap node `index`.
    pub(crate) fn pair_at(&self, index: usize) -> (&I, &P) {
        let node = &self.heap.nodes[index];
        (&self.store.items[node.slot], &node.priority)
    }

    pub(crate) fn pair_of_slot(&self, slot: usize) -> (&I, &P) {
        (&self.store.items[slot], self.heap.priority_of_slot(slot))
    }

    /// The heap index of the greatest priority, if any.
    pub(crate) fn max_index_with(
        &self,
        ordered: impl FnOnce(&Heap<P>) -> Option<usize>,
    ) -> Option<usize> {
        match self.unordered {
            Some(scans) => (scans.max)(&self.heap.nodes),
            None => ordered(&self.heap),
        }
    }

    /// The heap index of the least priority, if any; the root when the order holds.
    pub(crate) fn min_index(&self) -> Option<usize> {
        match self.unordered {
            Some(scans) => (scans.min)(&self.heap.nodes),
            None if self.heap.len() > 0 => Some(0),
            None => None,
        }
    }

    pub(crate) fn pair_at_mut(&mut self, index: usize) -> (&mut I, &P) {
        let node = &self.heap.nodes[index];
        (&mut self.store.items[node.slot], &node.priority)
    }
}

impl<I, P: Ord, H, D> Core<I, P, H, D> {
    pub(crate) fn mark_unordered(&mut self) {
        self.unordered = Some(Scans::new());
    }
}

impl<I, P: Ord, H, D: Discipline> Core<I, P, H, D> {
    /// Rebuilds the heap order if an earlier operation left it broken.
    pub(crate) fn ensure_ordered(&mut self) {
        if self.unordered.is_some() {
            D::build(&mut self.heap);
            self.unordered = None;
        }
    }

    /// Removes the node at heap `index` and its item. Bookkeeping is complete before the heap
    /// order is repaired, so a panicking `Ord` cannot leave the store and the heap out of step.
    pub(crate) fn remove_at(&mut self, index: usize) -> (I, P) {
        let (priority, freed, refix) = self.heap.remove(index);
        let item = self.store.swap_remove(freed);
        if refix {
            self.refix(index);
        }
        (item, priority)
    }

    /// Replaces the priority in heap node `index` and repairs the order.
    pub(crate) fn replace_at(&mut self, index: usize, priority: P) -> P {
        let old = core::mem::replace(&mut self.heap.nodes[index].priority, priority);
        self.refix(index);
        old
    }

    pub(crate) fn refix(&mut self, index: usize) {
        self.mark_unordered();
        D::fix(&mut self.heap, index);
        self.unordered = None;
    }
}

impl<I, P: Ord, H, D> Core<I, P, H, D> {
    /// The same elements, in the same iteration order, under another heap discipline.
    pub(crate) fn convert<E: Discipline>(self) -> Core<I, P, H, E> {
        let mut core = Core {
            store: self.store,
            heap: self.heap,
            unordered: None,
            discipline: PhantomData,
        };
        core.mark_unordered();
        core.ensure_ordered();
        core
    }
}
