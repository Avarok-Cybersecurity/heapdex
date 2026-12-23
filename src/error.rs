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
    IndexMap(indexmap::TryReserveError),
    Table(TableError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum TableError {
    CapacityOverflow,
    AllocError { layout: core::alloc::Layout },
}

impl From<alloc::collections::TryReserveError> for TryReserveError {
    fn from(error: alloc::collections::TryReserveError) -> Self {
        Self {
            kind: TryReserveErrorKind::Std(error),
        }
    }
}

impl From<indexmap::TryReserveError> for TryReserveError {
    fn from(error: indexmap::TryReserveError) -> Self {
        Self {
            kind: TryReserveErrorKind::IndexMap(error),
        }
    }
}

impl TryReserveError {
    pub(crate) fn from_table(error: hashbrown::TryReserveError) -> Self {
        let table = match error {
            hashbrown::TryReserveError::CapacityOverflow => TableError::CapacityOverflow,
            hashbrown::TryReserveError::AllocError { layout } => TableError::AllocError { layout },
        };
        Self {
            kind: TryReserveErrorKind::Table(table),
        }
    }
}

const CAPACITY_OVERFLOW: &str =
    "memory allocation failed because the computed capacity exceeded the collection's maximum";
const ALLOC_ERROR: &str = "memory allocation failed because the memory allocator returned an error";

impl fmt::Display for TryReserveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            TryReserveErrorKind::Std(error) => fmt::Display::fmt(error, f),
            TryReserveErrorKind::IndexMap(error) => fmt::Display::fmt(error, f),
            TryReserveErrorKind::Table(TableError::CapacityOverflow) => {
                f.write_str(CAPACITY_OVERFLOW)
            }
            TryReserveErrorKind::Table(TableError::AllocError { .. }) => f.write_str(ALLOC_ERROR),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for TryReserveError {}
