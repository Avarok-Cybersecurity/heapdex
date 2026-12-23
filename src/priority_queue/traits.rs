//! Standard trait implementations for [`PriorityQueue`].

use alloc::vec::Vec;
use core::fmt;
use core::hash::{BuildHasher, Hash};

use super::iterators::IterMut;
use super::PriorityQueue;
use crate::core_iterators::{IntoIter, Iter};
use crate::debug_fmt::HeapMap;
use crate::indexed::Duplicate;
use crate::DoublePriorityQueue;

impl<I: Clone, P: Clone, H: Clone> Clone for PriorityQueue<I, P, H> {
    fn clone(&self) -> Self {
        Self {
            core: self.core.clone(),
        }
    }
}

impl<I: fmt::Debug, P: fmt::Debug, H: fmt::Debug> fmt::Debug for PriorityQueue<I, P, H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PriorityQueue")
            .field("store", &HeapMap(&self.core))
            .finish()
    }
}

impl<I, P, H> Default for PriorityQueue<I, P, H>
where
    I: Hash + Eq,
    P: Ord,
    H: BuildHasher + Default,
{
    fn default() -> Self {
        Self::with_default_hasher()
    }
}

impl<I, P1, H1, P2, H2> PartialEq<PriorityQueue<I, P2, H2>> for PriorityQueue<I, P1, H1>
where
    I: Hash + Eq,
    P1: Ord + PartialEq<P2>,
    Option<P1>: PartialEq<Option<P2>>,
    P2: Ord,
    H1: BuildHasher,
    H2: BuildHasher,
{
    fn eq(&self, other: &PriorityQueue<I, P2, H2>) -> bool {
        self.len() == other.len()
            && self
                .iter()
                .all(|(item, priority)| other.get_priority(item).map_or(false, |p| priority == p))
    }
}

impl<I, P, H> Eq for PriorityQueue<I, P, H>
where
    I: Hash + Eq,
    P: Ord,
    H: BuildHasher,
{
}

impl<I, P, H> Extend<(I, P)> for PriorityQueue<I, P, H>
where
    I: Hash + Eq,
    P: Ord,
    H: BuildHasher,
{
    fn extend<T: IntoIterator<Item = (I, P)>>(&mut self, iter: T) {
        self.insert_all(iter, Duplicate::TakePriority);
    }
}

impl<I, P, H> FromIterator<(I, P)> for PriorityQueue<I, P, H>
where
    I: Hash + Eq,
    P: Ord,
    H: BuildHasher + Default,
{
    fn from_iter<IT>(iter: IT) -> Self
    where
        IT: IntoIterator<Item = (I, P)>,
    {
        let mut queue = Self::with_default_hasher();
        queue.insert_all(iter, Duplicate::TakeLast);
        queue
    }
}

impl<I, P, H> From<Vec<(I, P)>> for PriorityQueue<I, P, H>
where
    I: Hash + Eq,
    P: Ord,
    H: BuildHasher + Default,
{
    fn from(vec: Vec<(I, P)>) -> Self {
        let mut queue = Self::with_capacity_and_default_hasher(vec.len());
        queue.insert_all(vec, Duplicate::KeepFirst);
        queue
    }
}

impl<I, P, H> From<DoublePriorityQueue<I, P, H>> for PriorityQueue<I, P, H>
where
    I: Hash + Eq,
    P: Ord,
    H: BuildHasher,
{
    fn from(pq: DoublePriorityQueue<I, P, H>) -> Self {
        Self {
            core: pq.core.convert(),
        }
    }
}

impl<I, P, H> IntoIterator for PriorityQueue<I, P, H>
where
    I: Hash + Eq,
    P: Ord,
    H: BuildHasher,
{
    type Item = (I, P);
    type IntoIter = IntoIter<I, P>;

    fn into_iter(self) -> IntoIter<I, P> {
        IntoIter::new(self.core.into_parts())
    }
}

impl<'a, I, P, H> IntoIterator for &'a PriorityQueue<I, P, H>
where
    I: Hash + Eq,
    P: Ord,
    H: BuildHasher,
{
    type Item = (&'a I, &'a P);
    type IntoIter = Iter<'a, I, P>;

    fn into_iter(self) -> Iter<'a, I, P> {
        self.iter()
    }
}

impl<'a, I, P, H> IntoIterator for &'a mut PriorityQueue<I, P, H>
where
    I: Hash + Eq,
    P: Ord,
    H: BuildHasher,
{
    type Item = (&'a mut I, &'a mut P);
    type IntoIter = IterMut<'a, I, P, H>;

    fn into_iter(self) -> IterMut<'a, I, P, H> {
        self.iter_mut()
    }
}
