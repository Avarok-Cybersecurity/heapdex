#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod core_iterators;
mod debug_fmt;
pub mod double_priority_queue;
#[cfg(not(feature = "equivalent"))]
mod equivalence;
mod error;
mod heap;
mod index;
mod indexed;
pub mod priority_queue;
#[cfg(feature = "serde")]
mod serde_impls;
mod store;

pub use crate::double_priority_queue::DoublePriorityQueue;
#[cfg(not(feature = "equivalent"))]
pub use crate::equivalence::Equivalent;
pub use crate::priority_queue::PriorityQueue;
#[cfg(feature = "equivalent")]
#[doc(no_inline)]
pub use equivalent::Equivalent;
pub use error::TryReserveError;
