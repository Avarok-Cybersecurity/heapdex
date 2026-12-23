//! Iterators shared by both queues. All visit the elements in iteration order (insertion
//! order, with each removal moving the last element into the freed place), are
//! double-ended and report their exact length.

use alloc::vec;
use core::iter::FusedIterator;
use core::slice;

use crate::heap::Node;
use crate::indexed::{Core, Parts};

/// Borrowing iterator over `(&item, &priority)`, made by `iter()` and `&queue`.
pub struct Iter<'a, I: 'a, P: 'a> {
    items: slice::Iter<'a, I>,
    pos: slice::Iter<'a, usize>,
    nodes: &'a [Node<P>],
}

impl<'a, I: 'a, P: 'a> Iter<'a, I, P> {
    pub(crate) fn new<H, D>(core: &'a Core<I, P, H, D>) -> Self {
        Self {
            items: core.store.items.iter(),
            pos: core.heap.pos.iter(),
            nodes: &core.heap.nodes,
        }
    }
}

impl<'a, I: 'a, P: 'a> Iterator for Iter<'a, I, P> {
    type Item = (&'a I, &'a P);

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.items.next()?;
        let index = *self.pos.next()?;
        Some((item, &self.nodes[index].priority))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.items.size_hint()
    }
}

impl<I, P> DoubleEndedIterator for Iter<'_, I, P> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let item = self.items.next_back()?;
        let index = *self.pos.next_back()?;
        Some((item, &self.nodes[index].priority))
    }
}

impl<I, P> ExactSizeIterator for Iter<'_, I, P> {}
impl<I, P> FusedIterator for Iter<'_, I, P> {}

/// Owning iterator over `(item, priority)`, made by `into_iter()`.
pub struct IntoIter<I, P> {
    parts: Parts<I, P>,
}

impl<I, P> IntoIter<I, P> {
    pub(crate) fn new(parts: Parts<I, P>) -> Self {
        Self { parts }
    }
}

impl<I, P> Iterator for IntoIter<I, P> {
    type Item = (I, P);

    fn next(&mut self) -> Option<Self::Item> {
        Some((self.parts.items.next()?, self.parts.nodes.next()?.priority))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.parts.items.size_hint()
    }
}

impl<I, P> DoubleEndedIterator for IntoIter<I, P> {
    fn next_back(&mut self) -> Option<Self::Item> {
        Some((
            self.parts.items.next_back()?,
            self.parts.nodes.next_back()?.priority,
        ))
    }
}

impl<I, P> ExactSizeIterator for IntoIter<I, P> {}
impl<I, P> FusedIterator for IntoIter<I, P> {}

/// Draining iterator over `(item, priority)`, made by `drain()`. The queue is empty as soon
/// as it is created; elements not taken are dropped with it.
pub struct Drain<'a, I: 'a, P: 'a> {
    items: vec::Drain<'a, I>,
    nodes: vec::Drain<'a, Node<P>>,
}

impl<'a, I: 'a, P: 'a> Drain<'a, I, P> {
    pub(crate) fn new<H, D>(core: &'a mut Core<I, P, H, D>) -> Self {
        let (items, nodes) = core.drain_parts();
        Self { items, nodes }
    }
}

impl<'a, I: 'a, P: 'a> Iterator for Drain<'a, I, P> {
    type Item = (I, P);

    fn next(&mut self) -> Option<Self::Item> {
        Some((self.items.next()?, self.nodes.next()?.priority))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.items.size_hint()
    }
}

impl<I, P> DoubleEndedIterator for Drain<'_, I, P> {
    fn next_back(&mut self) -> Option<Self::Item> {
        Some((self.items.next_back()?, self.nodes.next_back()?.priority))
    }
}

impl<I, P> ExactSizeIterator for Drain<'_, I, P> {}
impl<I, P> FusedIterator for Drain<'_, I, P> {}
