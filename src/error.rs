//! The error returned by `try_reserve` and `try_reserve_exact`.

use core::fmt;

/// The capacity of a queue could not be reserved: the computed capacity overflowed, or the
/// allocator refused the request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TryReserveError {
    kind: TryReserveErrorKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum TryReserveErrorKind {
    Std(alloc::collections::TryReserveError),
}

impl From<alloc::collections::TryReserveError> for TryReserveError {
    fn from(error: alloc::collections::TryReserveError) -> Self {
        Self {
            kind: TryReserveErrorKind::Std(error),
        }
    }
}

impl fmt::Display for TryReserveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let TryReserveErrorKind::Std(error) = &self.kind;
        fmt::Display::fmt(error, f)
    }
}

#[cfg(feature = "std")]
impl std::error::Error for TryReserveError {}
