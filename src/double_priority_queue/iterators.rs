//! Iterators specific to [`DoublePriorityQueue`](super::DoublePriorityQueue).

use core::hash::BuildHasher;
use core::marker::PhantomData;
use core::slice;

use super::DoublePriorityQueue;
use core::iter::FusedIterator;

use crate::heap::{MinMax, Node};
use crate::indexed::Core;

#[cfg(feature = "std")]
type DefaultHasher = std::collections::hash_map::RandomState;

/// Mutable iterator over `(&mut item, &mut priority)` in iteration order, made by
/// `iter_mut()` and `&mut queue`. Priorities may be changed; the heap order is restored by the
/// next operation on the queue that needs it, so values written through these references are
/// always taken into account.
#[cfg(feature = "std")]
pub struct IterMut<'a, I: 'a, P, H: 'a = DefaultHasher>
where
    P: Ord + 'a,
{
    pairs: core::iter::Zip<slice::IterMut<'a, I>, slice::IterMut<'a, Node<P>>>,
    hasher: PhantomData<&'a mut H>,
}

/// Mutable iterator over `(&mut item, &mut priority)` in iteration order.
#[cfg(not(feature = "std"))]
pub struct IterMut<'a, I: 'a, P, H: 'a>
where
    P: Ord + 'a,
{
    pairs: core::iter::Zip<slice::IterMut<'a, I>, slice::IterMut<'a, Node<P>>>,
    hasher: PhantomData<&'a mut H>,
}

impl<'a, I: 'a, P: Ord + 'a, H: 'a> IterMut<'a, I, P, H> {
    pub(crate) fn new<D>(core: &'a mut Core<I, P, H, D>) -> Self {
        let aligned = core.aligned_mut();
        Self {
            pairs: aligned.items.iter_mut().zip(aligned.nodes.iter_mut()),
            hasher: PhantomData,
        }
    }
}

impl<'a, I: 'a, P, H> Iterator for IterMut<'a, I, P, H>
where
    P: Ord + 'a,
    H: BuildHasher + 'a,
{
    type Item = (&'a mut I, &'a mut P);

    fn next(&mut self) -> Option<Self::Item> {
        self.pairs
            .next()
            .map(|(item, node)| (item, &mut node.priority))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.pairs.size_hint()
    }
}

impl<'a, I: 'a, P, H> DoubleEndedIterator for IterMut<'a, I, P, H>
where
    P: Ord + 'a,
    H: BuildHasher + 'a,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        self.pairs
            .next_back()
            .map(|(item, node)| (item, &mut node.priority))
    }
}

impl<I, P, H> ExactSizeIterator for IterMut<'_, I, P, H>
where
    P: Ord,
    H: BuildHasher,
{
}

impl<I, P, H> FusedIterator for IterMut<'_, I, P, H>
where
    P: Ord,
    H: BuildHasher,
{
}

/// Owning iterator that pops from the least priority up (`next`) and from the greatest down
/// (`next_back`), made by `into_sorted_iter()`.
#[cfg(feature = "std")]
pub struct IntoSortedIter<I, P, H = DefaultHasher>
where
    P: Ord,
{
    pub(crate) queue: DoublePriorityQueue<I, P, H>,
}

/// Owning iterator that pops from the least priority up and from the greatest down.
#[cfg(not(feature = "std"))]
pub struct IntoSortedIter<I, P, H>
where
    P: Ord,
{
    pub(crate) queue: DoublePriorityQueue<I, P, H>,
}

impl<I, P, H> Iterator for IntoSortedIter<I, P, H>
where
    P: Ord,
{
    type Item = (I, P);

    fn next(&mut self) -> Option<Self::Item> {
        self.queue.pop_min()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.queue.len(), Some(self.queue.len()))
    }
}

impl<I, P, H> DoubleEndedIterator for IntoSortedIter<I, P, H>
where
    P: Ord,
{
    fn next_back(&mut self) -> Option<(I, P)> {
        self.queue.pop_max()
    }
}

impl<I, P, H> ExactSizeIterator for IntoSortedIter<I, P, H> where P: Ord {}

impl<I, P, H> FusedIterator for IntoSortedIter<I, P, H> where P: Ord {}

/// Lazy iterator that removes and yields the elements a predicate selects, made by
/// `extract_if()`. Elements not reached before it is dropped stay in the queue.
#[cfg(feature = "std")]
pub struct ExtractIf<'a, I: 'a, P, F, H: 'a = DefaultHasher>
where
    P: Ord + 'a,
{
    core: &'a mut Core<I, P, H, MinMax>,
    predicate: F,
    cursor: usize,
}

/// Lazy iterator that removes and yields the elements a predicate selects.
#[cfg(not(feature = "std"))]
pub struct ExtractIf<'a, I: 'a, P, F, H: 'a>
where
    P: Ord + 'a,
{
    core: &'a mut Core<I, P, H, MinMax>,
    predicate: F,
    cursor: usize,
}

impl<'a, I: 'a, P: Ord + 'a, F, H: 'a> ExtractIf<'a, I, P, F, H> {
    pub(crate) fn new(core: &'a mut Core<I, P, H, MinMax>, predicate: F) -> Self {
        core.begin_extract();
        Self {
            core,
            predicate,
            cursor: 0,
        }
    }
}

impl<'a, I: 'a, P, F, H> Iterator for ExtractIf<'a, I, P, F, H>
where
    P: Ord + 'a,
    F: FnMut(&mut I, &mut P) -> bool,
    H: BuildHasher + 'a,
{
    type Item = (I, P);

    fn next(&mut self) -> Option<Self::Item> {
        self.core
            .extract_next(&mut self.cursor, &mut self.predicate)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.core.len() - self.cursor))
    }
}
