//! Views of the queue in slot order, for iteration: the nodes are first permuted so that
//! `nodes[s]` holds the priority of `items[s]`, then items and priorities are handed out as
//! two parallel sequences.

use alloc::vec::{self, Vec};

use super::Core;
use crate::heap::Node;

/// Items and priorities in slot order, owned.
pub(crate) struct Parts<I, P> {
    pub(crate) items: vec::IntoIter<I>,
    pub(crate) nodes: vec::IntoIter<Node<P>>,
}

/// Items and priorities in slot order, mutably borrowed. The heap order is marked broken and
/// is rebuilt by the next operation that needs it, after this borrow has ended, so priorities
/// written through these references are always taken into account.
pub(crate) struct Aligned<'a, I, P> {
    pub(crate) items: &'a mut [I],
    pub(crate) nodes: &'a mut [Node<P>],
}

impl<I, P: Ord, H, D> Core<I, P, H, D> {
    pub(crate) fn aligned_mut(&mut self) -> Aligned<'_, I, P> {
        self.heap.align();
        self.mark_unordered();
        Aligned {
            items: &mut self.store.items,
            nodes: &mut self.heap.nodes,
        }
    }
}

impl<I, P, H, D> Core<I, P, H, D> {
    pub(crate) fn into_parts(mut self) -> Parts<I, P> {
        self.heap.align();
        Parts {
            items: self.store.into_items().into_iter(),
            nodes: self.heap.nodes.into_iter(),
        }
    }

    pub(crate) fn drain_parts(&mut self) -> (vec::Drain<'_, I>, vec::Drain<'_, Node<P>>) {
        self.heap.align();
        self.store.forget_index();
        self.heap.pos.clear();
        self.unordered = None;
        (self.store.items.drain(..), self.heap.nodes.drain(..))
    }

    pub(crate) fn into_items(self) -> Vec<I> {
        self.store.into_items()
    }
}
