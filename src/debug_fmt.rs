//! `Debug` output in the shape `priority-queue` prints: a map from `Index(slot)` to
//! `(item, priority)`, listed in heap order.

use core::fmt;

use crate::indexed::Core;

struct Index(usize);

impl fmt::Debug for Index {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Index").field(&self.0).finish()
    }
}

pub(crate) struct HeapMap<'a, I, P, H, D>(pub(crate) &'a Core<I, P, H, D>);

impl<I: fmt::Debug, P: fmt::Debug, H, D> fmt::Debug for HeapMap<'_, I, P, H, D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let core = self.0;
        let entries = core.heap.nodes.iter().map(|node| {
            (
                Index(node.slot),
                (&core.store.items[node.slot], &node.priority),
            )
        });
        f.debug_map().entries(entries).finish()
    }
}
