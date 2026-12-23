//! [`PriorityQueue`]: a max-priority queue of unique items, built on a 4-ary heap with a
//! position index, so any element can be found, re-prioritised or removed by item.

use core::hash::{BuildHasher, Hash};

use crate::core_iterators::{Drain, Iter};
use crate::heap::Max4;
use crate::indexed::Core;
use crate::TryReserveError;

pub mod iterators;
mod mutate;
mod traits;

/// A priority queue of unique items: the element with the greatest priority comes out
/// first. Items are identified by `Hash` and `Eq`, so the queue also maps each item to its
/// priority and can change or remove an element by item. Use `core::cmp::Reverse` for a
/// min-queue.
///
/// ```
/// use heapdex::PriorityQueue;
///
/// let mut queue = PriorityQueue::new();
/// queue.push("apples", 5);
/// queue.push("bananas", 8);
/// queue.change_priority("apples", 10);
/// assert_eq!(queue.pop(), Some(("apples", 10)));
/// ```
#[cfg(feature = "std")]
pub struct PriorityQueue<I, P, H = std::collections::hash_map::RandomState> {
    pub(crate) core: Core<I, P, H, Max4>,
}

/// A priority queue of unique items: the element with the greatest priority comes out
/// first. Without the `std` feature the hasher type has no default.
#[cfg(not(feature = "std"))]
pub struct PriorityQueue<I, P, H> {
    pub(crate) core: Core<I, P, H, Max4>,
}

#[cfg(feature = "std")]
impl<I, P> PriorityQueue<I, P>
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

impl<I, P, H> PriorityQueue<I, P, H>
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

impl<I, P, H> PriorityQueue<I, P, H>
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

impl<I, P, H> PriorityQueue<I, P, H> {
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

    /// The element with the greatest priority, without removing it. O(1).
    pub fn peek(&self) -> Option<(&I, &P)> {
        let index = self
            .core
            .max_index_with(|heap| if heap.len() > 0 { Some(0) } else { None })?;
        Some(self.core.pair_at(index))
    }

    /// An iterator over the elements in insertion order (removals move the last element into
    /// the freed place). The order is not a priority order.
    pub fn iter(&self) -> Iter<'_, I, P> {
        Iter::new(&self.core)
    }

    /// Removes every element.
    pub fn clear(&mut self) {
        self.core.clear();
    }

    /// Removes every element and returns them in iteration order. The queue is empty
    /// afterwards even if the iterator is dropped early.
    pub fn drain(&mut self) -> Drain<'_, I, P> {
        Drain::new(&mut self.core)
    }

    /// The items, in iteration order; priorities are dropped.
    pub fn into_vec(self) -> alloc::vec::Vec<I> {
        self.core.into_items()
    }
}
