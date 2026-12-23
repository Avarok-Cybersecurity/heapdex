//! serde support (feature `serde`): a queue is a sequence of `(item, priority)` tuples in
//! iteration order. Deserializing keeps the last pair of a repeated item.

use alloc::vec::Vec;
use core::fmt;
use core::hash::{BuildHasher, Hash};
use core::marker::PhantomData;

use serde::de::{Deserialize, Deserializer, SeqAccess, Visitor};
use serde::ser::{Serialize, SerializeSeq, Serializer};

use crate::core_iterators::Iter;
use crate::indexed::Duplicate;
use crate::{DoublePriorityQueue, PriorityQueue};

/// The most elements a length hint from the input may pre-allocate.
const CAUTIOUS_CAPACITY: usize = 4096;

fn serialize_pairs<S: Serializer, I: Serialize, P: Serialize>(
    pairs: Iter<'_, I, P>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut seq = serializer.serialize_seq(Some(pairs.len()))?;
    for pair in pairs {
        seq.serialize_element(&pair)?;
    }
    seq.end()
}

struct PairsVisitor<I, P>(PhantomData<fn() -> (I, P)>);

impl<'de, I: Deserialize<'de>, P: Deserialize<'de>> Visitor<'de> for PairsVisitor<I, P> {
    type Value = Vec<(I, P)>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("A priority queue")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut pairs = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(CAUTIOUS_CAPACITY));
        while let Some(pair) = seq.next_element()? {
            pairs.push(pair);
        }
        Ok(pairs)
    }
}

macro_rules! serde_impls {
    ($queue:ident) => {
        impl<I, P, H> Serialize for $queue<I, P, H>
        where
            I: Hash + Eq + Serialize,
            P: Ord + Serialize,
            H: BuildHasher,
        {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serialize_pairs(self.iter(), serializer)
            }
        }

        impl<'de, I, P, H> Deserialize<'de> for $queue<I, P, H>
        where
            I: Hash + Eq + Deserialize<'de>,
            P: Ord + Deserialize<'de>,
            H: BuildHasher + Default,
        {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let pairs = deserializer.deserialize_seq(PairsVisitor(PhantomData))?;
                let mut queue = Self::with_capacity_and_default_hasher(pairs.len());
                queue.insert_all(pairs, Duplicate::TakeLast);
                Ok(queue)
            }
        }
    };
}

serde_impls!(PriorityQueue);
serde_impls!(DoublePriorityQueue);
