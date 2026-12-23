//! [`DoubleDoublePriorityQueue`]: a queue of unique items whose least and greatest elements can
//! both be taken, built on a min-max heap with a position index.

use core::hash::{BuildHasher, Hash};

use crate::core_iterators::{Drain, Iter};
use crate::heap::MinMax;
use crate::indexed::Core;
use crate::TryReserveError;

mod ends;
pub mod iterators;
mod mutate;
mod traits;

/// A double-ended priority queue of unique items: both the element with the least priority
/// and the one with the greatest can be peeked and popped. Items are identified by `Hash` and
/// `Eq`, so any element can also be found, re-prioritised or removed by item.
///
/// ```
/// use heapdex::DoublePriorityQueue;
///
/// let mut queue = DoublePriorityQueue::new();
/// queue.push("apples", 5);
/// queue.push("bananas", 8);
/// queue.push("cherries", 1);
/// assert_eq!(queue.pop_min(), Some(("cherries", 1)));
/// assert_eq!(queue.pop_max(), Some(("bananas", 8)));
/// ```
#[cfg(feature = "std")]
pub struct DoublePriorityQueue<I, P, H = std::collections::hash_map::RandomState> {
    pub(crate) core: Core<I, P, H, MinMax>,
}

/// A double-ended priority queue of unique items. Without the `std` feature the hasher type
/// has no default.
#[cfg(not(feature = "std"))]
pub struct DoublePriorityQueue<I, P, H> {
    pub(crate) core: Core<I, P, H, MinMax>,
}

#[cfg(feature = "std")]
impl<I, P> DoublePriorityQueue<I, P>
where
    P: Ord,
    I: Hash + Eq,
{
    /// An empty queue with the default `RandomState` hasher. Allocates nothing.
    pub fn new() -> Self {
        Self::with_capacity(0)
    }

    /// An empty queue with room for at least `capacity` elements.
    pub fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_and_default_hasher(capacity)
    }
}

impl<I, P, H> DoublePriorityQueue<I, P, H>
where
    P: Ord,
    I: Hash + Eq,
    H: BuildHasher + Default,
{
    /// An empty queue with `H::default()` as its hasher.
    pub fn with_default_hasher() -> Self {
        Self::with_capacity_and_default_hasher(0)
    }

    /// An empty queue with room for at least `capacity` elements and `H::default()`.
    pub fn with_capacity_and_default_hasher(capacity: usize) -> Self {
        Self::with_capacity_and_hasher(capacity, H::default())
    }
}

impl<I, P, H> DoublePriorityQueue<I, P, H>
where
    P: Ord,
    I: Hash + Eq,
    H: BuildHasher,
{
    /// An empty queue using `hash_builder`. Usable in `const` and `static` initialisers.
    pub const fn with_hasher(hash_builder: H) -> Self {
        Self {
            core: Core::with_hasher(hash_builder),
        }
    }

    /// An empty queue with room for at least `capacity` elements, using `hash_builder`.
    pub fn with_capacity_and_hasher(capacity: usize, hash_builder: H) -> Self {
        Self {
            core: Core::with_capacity_and_hasher(capacity, hash_builder),
        }
    }
}

impl<I, P, H> DoublePriorityQueue<I, P, H> {
    /// How many elements the queue can hold without reallocating (a lower bound).
    pub fn capacity(&self) -> usize {
        self.core.capacity()
    }

    /// Shrinks the storage as close to `len()` as the allocator allows.
    pub fn shrink_to_fit(&mut self) {
        self.core.shrink_to_fit();
    }

    /// Reserves room for at least `additional` more elements.
    ///
    /// # Panics
    /// If the new capacity overflows `usize`.
    pub fn reserve(&mut self, additional: usize) {
        self.core.reserve(additional);
    }

    /// Reserves room for exactly `additional` more elements, as far as the allocator allows.
    ///
    /// # Panics
    /// If the new capacity overflows `usize`.
    pub fn reserve_exact(&mut self, additional: usize) {
        self.core.reserve_exact(additional);
    }

    /// Like [`reserve`](Self::reserve), returning an error instead of panicking.
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.core.try_reserve(additional, false)
    }

    /// Like [`reserve_exact`](Self::reserve_exact), returning an error instead of panicking.
    pub fn try_reserve_exact(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.core.try_reserve(additional, true)
    }

    /// The number of elements.
    pub fn len(&self) -> usize {
        self.core.len()
    }

    /// Whether the queue holds no element.
    pub fn is_empty(&self) -> bool {
        self.core.len() == 0
    }

    /// The element with the least priority, without removing it. O(1).
    pub fn peek_min(&self) -> Option<(&I, &P)> {
        Some(self.core.pair_at(self.core.min_index()?))
    }

    /// An iterator over the elements in insertion order (removals move the last element into
    /// the freed place). The order is not a priority order.
    pub fn iter(&self) -> Iter<'_, I, P> {
        Iter::new(&self.core)
    }

    /// Removes every element and returns them in iteration order. The queue is empty
    /// afterwards even if the iterator is dropped early.
    pub fn drain(&mut self) -> Drain<'_, I, P> {
        Drain::new(&mut self.core)
    }
}
