//! Heap nodes and the position index, shared by both heap disciplines.
//!
//! `nodes` holds the priorities in heap order, each next to the slot of its item. `pos` maps a
//! slot back to its node. Every move of a node goes through [`Heap::swap`], which writes both
//! position entries, so a panic in a user comparison can never leave the two out of step.

use alloc::vec::Vec;

mod max4;
mod minmax;

pub(crate) use max4::Max4;
pub(crate) use minmax::MinMax;

#[derive(Clone)]
pub(crate) struct Node<P> {
    pub(crate) priority: P,
    pub(crate) slot: usize,
}

#[derive(Clone)]
pub(crate) struct Heap<P> {
    pub(crate) nodes: Vec<Node<P>>,
    pub(crate) pos: Vec<usize>,
}

/// Linear scans for the ends of an unordered heap, captured where `P: Ord` is known so that
/// methods without that bound (`peek`, `peek_min`) can still answer correctly.
pub(crate) struct Scans<P> {
    pub(crate) min: fn(&[Node<P>]) -> Option<usize>,
    pub(crate) max: fn(&[Node<P>]) -> Option<usize>,
}

impl<P> Clone for Scans<P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> Copy for Scans<P> {}

impl<P: Ord> Scans<P> {
    pub(crate) fn new() -> Self {
        Self {
            min: scan_min::<P>,
            max: scan_max::<P>,
        }
    }
}

fn scan_min<P: Ord>(nodes: &[Node<P>]) -> Option<usize> {
    (0..nodes.len()).min_by(|&a, &b| nodes[a].priority.cmp(&nodes[b].priority))
}

fn scan_max<P: Ord>(nodes: &[Node<P>]) -> Option<usize> {
    (0..nodes.len()).max_by(|&a, &b| nodes[a].priority.cmp(&nodes[b].priority))
}

/// A heap order. `fix` restores the order after the node at `index` changed (or was put there);
/// `build` establishes it for arbitrary contents.
pub(crate) trait Discipline {
    fn fix<P: Ord>(heap: &mut Heap<P>, index: usize);
    fn build<P: Ord>(heap: &mut Heap<P>);
}

impl<P> Heap<P> {
    pub(crate) const fn new() -> Self {
        Self {
            nodes: Vec::new(),
            pos: Vec::new(),
        }
    }

    pub(crate) fn with_capacity(capacity: usize) -> Self {
        Self {
            nodes: Vec::with_capacity(capacity),
            pos: Vec::with_capacity(capacity),
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.nodes.len()
    }

    pub(crate) fn swap(&mut self, a: usize, b: usize) {
        self.nodes.swap(a, b);
        self.pos[self.nodes[a].slot] = a;
        self.pos[self.nodes[b].slot] = b;
    }

    pub(crate) fn priority(&self, index: usize) -> &P {
        &self.nodes[index].priority
    }

    pub(crate) fn priority_of_slot(&self, slot: usize) -> &P {
        &self.nodes[self.pos[slot]].priority
    }

    pub(crate) fn reserve(&mut self, additional: usize) {
        self.nodes.reserve(additional);
        self.pos.reserve(additional);
    }

    /// Appends a node for the new slot `pos.len()`; returns its index.
    pub(crate) fn push(&mut self, priority: P) -> usize {
        let index = self.nodes.len();
        self.reserve(1);
        self.nodes.push(Node {
            priority,
            slot: self.pos.len(),
        });
        self.pos.push(index);
        index
    }

    /// Removes the node at `index` (moving the last node into its place) and the slot it
    /// points to (moving the last slot into it). Returns the priority, the freed slot and
    /// whether a node now sits at `index` and needs fixing. Calls no user code.
    pub(crate) fn remove(&mut self, index: usize) -> (P, usize, bool) {
        let last = self.nodes.len() - 1;
        self.swap(index, last);
        let node = self.nodes.pop().expect("remove from a non-empty heap");
        let freed = node.slot;
        let moved = self.pos.len() - 1;
        self.pos.swap_remove(freed);
        if freed != moved {
            let at = self.pos[freed];
            self.nodes[at].slot = freed;
        }
        (node.priority, freed, index < self.nodes.len())
    }

    /// Permutes the nodes so that `nodes[s].slot == s` for every slot. Calls no user code.
    pub(crate) fn align(&mut self) {
        for index in 0..self.nodes.len() {
            while self.nodes[index].slot != index {
                let target = self.nodes[index].slot;
                self.nodes.swap(index, target);
            }
        }
        for (slot, pos) in self.pos.iter_mut().enumerate() {
            *pos = slot;
        }
    }

    /// Removes the node of `slot` from an aligned heap, keeping it aligned.
    pub(crate) fn swap_remove_aligned(&mut self, slot: usize) -> P {
        let node = self.nodes.swap_remove(slot);
        self.pos.pop();
        if slot < self.nodes.len() {
            self.nodes[slot].slot = slot;
        }
        node.priority
    }

    /// Exchanges the nodes of two slots of an aligned heap, keeping it aligned.
    pub(crate) fn swap_aligned(&mut self, a: usize, b: usize) {
        self.nodes.swap(a, b);
        self.nodes[a].slot = a;
        self.nodes[b].slot = b;
    }

    pub(crate) fn clear(&mut self) {
        self.nodes.clear();
        self.pos.clear();
    }

    pub(crate) fn capacity(&self) -> usize {
        self.nodes.capacity().min(self.pos.capacity())
    }
}

#[cfg(test)]
mod tests;
