#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod core_iterators;
mod debug_fmt;
pub mod double_priority_queue;
mod error;
mod heap;
mod indexed;
pub mod priority_queue;
#[cfg(feature = "serde")]
mod serde_impls;
mod store;

pub use crate::double_priority_queue::DoublePriorityQueue;
pub use crate::priority_queue::PriorityQueue;
pub use error::TryReserveError;
