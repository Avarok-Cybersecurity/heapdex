//! Iterators specific to [`PriorityQueue`](super::PriorityQueue).

use core::hash::BuildHasher;
use core::marker::PhantomData;
use core::slice;

use super::PriorityQueue;
use crate::heap::{Max4, Node};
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

/// Owning iterator that pops the elements from the greatest priority to the least, made by
/// `into_sorted_iter()`.
#[cfg(feature = "std")]
pub struct IntoSortedIter<I, P, H = DefaultHasher> {
    pub(crate) queue: PriorityQueue<I, P, H>,
}

/// Owning iterator that pops the elements from the greatest priority to the least.
#[cfg(not(feature = "std"))]
pub struct IntoSortedIter<I, P, H> {
    pub(crate) queue: PriorityQueue<I, P, H>,
}

impl<I, P, H> Iterator for IntoSortedIter<I, P, H>
where
    P: Ord,
{
    type Item = (I, P);

    fn next(&mut self) -> Option<Self::Item> {
        self.queue.pop()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.queue.len(), Some(self.queue.len()))
    }
}

/// Lazy iterator that removes and yields the elements a predicate selects, made by
/// `extract_if()`. Elements not reached before it is dropped stay in the queue.
#[cfg(feature = "std")]
pub struct ExtractIf<'a, I: 'a, P, F, H: 'a = DefaultHasher>
where
    P: Ord + 'a,
{
    core: &'a mut Core<I, P, H, Max4>,
    predicate: F,
    cursor: usize,
}

/// Lazy iterator that removes and yields the elements a predicate selects.
#[cfg(not(feature = "std"))]
pub struct ExtractIf<'a, I: 'a, P, F, H: 'a>
where
    P: Ord + 'a,
{
    core: &'a mut Core<I, P, H, Max4>,
    predicate: F,
    cursor: usize,
}

impl<'a, I: 'a, P: Ord + 'a, F, H: 'a> ExtractIf<'a, I, P, F, H> {
    pub(crate) fn new(core: &'a mut Core<I, P, H, Max4>, predicate: F) -> Self {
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
