//! The lookup trait, for a build without the `equivalent` crate.

use core::borrow::Borrow;

/// A value that can stand for a key of type `K` in a lookup: `q.get("text")` in a queue of
/// `String`s, or a probe type of your own.
///
/// An implementation must agree with `K`: a probe equal to a key must also hash as it does.
///
/// It has the shape of the trait of the same name in the `equivalent` crate. With the feature
/// `equivalent` this name *is* that trait, so an `impl heapdex::Equivalent<K>` compiles either
/// way, and with the feature, types that implement the crate's trait work here too.
///
/// ```
/// use heapdex::{Equivalent, PriorityQueue};
///
/// #[derive(Hash)]
/// struct Pair<'a>(&'a str, u8);
///
/// impl Equivalent<(String, u8)> for Pair<'_> {
///     fn equivalent(&self, key: &(String, u8)) -> bool {
///         self.0 == key.0 && self.1 == key.1
///     }
/// }
///
/// let mut queue = PriorityQueue::new();
/// queue.push((String::from("a"), 1), 10);
/// assert_eq!(queue.get_priority(&Pair("a", 1)), Some(&10));
/// ```
pub trait Equivalent<K: ?Sized> {
    /// Whether this value stands for `key`.
    fn equivalent(&self, key: &K) -> bool;
}

impl<Q: ?Sized + Eq, K: ?Sized + Borrow<Q>> Equivalent<K> for Q {
    fn equivalent(&self, key: &K) -> bool {
        *self == *key.borrow()
    }
}
