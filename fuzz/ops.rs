//! The calls that `PriorityQueue` and `DoublePriorityQueue` share, as data, and what they do to the
//! model: a `BTreeMap` from item to priority, which finds an end by looking at every entry.

use arbitrary::Arbitrary;
use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hasher};

pub type Model = BTreeMap<u8, i8>;

#[derive(Arbitrary, Debug)]
pub enum Op {
    Push(u8, i8),
    PushIncrease(u8, i8),
    PushDecrease(u8, i8),
    Change(u8, i8),
    ChangeBy(u8, i8),
    Remove(u8),
    PopFirst,
    PopLast,
    PopFirstIf(i8),
    PopLastIf(i8),
    Extend(Vec<(u8, i8)>),
    Append(Vec<(u8, i8)>),
    Retain(u8, i8),
    Extract(u8, u8),
    AddToSome(u8, i8),
    Shrink,
    Reserve(u8),
    Clear,
    Drain(u8),
    Rebuild,
}

/// A hasher that sends many items to few places when `bits` is small.
#[derive(Clone, Default)]
pub struct Crowded {
    bits: u8,
    hash: u64,
}

impl Crowded {
    pub fn new(bits: u8) -> Self {
        Crowded {
            bits: bits % 9,
            hash: 0,
        }
    }
}

impl BuildHasher for Crowded {
    type Hasher = Self;
    fn build_hasher(&self) -> Self {
        Crowded {
            bits: self.bits,
            hash: 0,
        }
    }
}

impl Hasher for Crowded {
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.hash = (self.hash << 8 | u64::from(byte)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
    }
    fn finish(&self) -> u64 {
        self.hash & ((1 << self.bits) - 1)
    }
}

/// Everything both kinds of queue do.
#[macro_export]
macro_rules! step {
    ($queue:expr, $model:expr, $hasher:expr, $op:expr, $queue_type:ident) => {{
        let (queue, model) = (&mut $queue, &mut $model);
        match $op {
            Op::Push(k, p) => assert_eq!(queue.push(k, p), model.insert(k, p)),
            Op::PushIncrease(k, p) => {
                let old = model.get(&k).copied();
                let kept = old.is_some_and(|old| old >= p);
                assert_eq!(queue.push_increase(k, p), if kept { Some(p) } else { old });
                model.entry(k).and_modify(|v| *v = p.max(*v)).or_insert(p);
            }
            Op::PushDecrease(k, p) => {
                let old = model.get(&k).copied();
                let kept = old.is_some_and(|old| old <= p);
                assert_eq!(queue.push_decrease(k, p), if kept { Some(p) } else { old });
                model.entry(k).and_modify(|v| *v = p.min(*v)).or_insert(p);
            }
            Op::Change(k, p) => {
                let old = model.get_mut(&k).map(|v| std::mem::replace(v, p));
                assert_eq!(queue.change_priority(&k, p), old);
            }
            Op::ChangeBy(k, d) => {
                let there = model.get_mut(&k).map(|v| *v = v.wrapping_add(d)).is_some();
                assert_eq!(
                    queue.change_priority_by(&k, |v| *v = v.wrapping_add(d)),
                    there
                );
            }
            Op::Remove(k) => assert_eq!(queue.remove(&k), model.remove_entry(&k)),
            Op::Extend(pairs) => {
                queue.extend(pairs.iter().copied());
                model.extend(pairs);
            }
            Op::Append(pairs) => {
                let other: Model = pairs.into_iter().collect();
                let mut more = $queue_type::with_hasher($hasher.clone());
                more.extend(other.iter().map(|(&k, &p)| (k, p)));
                let theirs_win = more.len() > queue.len();
                queue.append(&mut more);
                assert!(more.is_empty() && more.iter().next().is_none());
                for (k, p) in other {
                    if theirs_win || !model.contains_key(&k) {
                        model.insert(k, p);
                    }
                }
            }
            Op::Retain(n, d) => {
                let keep = |k: u8| k % (n % 5 + 1) != 0;
                queue.retain_mut(|k, p| {
                    *p = p.wrapping_add(d);
                    keep(*k)
                });
                model.iter_mut().for_each(|(_, p)| *p = p.wrapping_add(d));
                model.retain(|k, _| keep(*k));
            }
            Op::Extract(n, take) => {
                let wanted = |k: u8| k % (n % 5 + 1) == 0;
                let count = model.keys().filter(|&&k| wanted(k)).count();
                let out: Vec<(u8, i8)> = queue
                    .extract_if(|k, _| wanted(*k))
                    .take(usize::from(take))
                    .collect();
                assert_eq!(out.len(), count.min(usize::from(take)));
                for (k, p) in out {
                    assert!(wanted(k));
                    assert_eq!(model.remove(&k), Some(p));
                }
            }
            Op::AddToSome(n, d) => {
                let some: Vec<u8> = queue.iter().map(|(&k, _)| k).take(usize::from(n)).collect();
                queue
                    .iter_mut()
                    .take(usize::from(n))
                    .for_each(|(_, p)| *p = p.wrapping_add(d));
                some.iter().for_each(|k| {
                    model.entry(*k).and_modify(|p| *p = p.wrapping_add(d));
                });
            }
            Op::Shrink => queue.shrink_to_fit(),
            Op::Reserve(n) => {
                queue.reserve(usize::from(n));
                assert!(queue.capacity() >= queue.len() + usize::from(n));
            }
            Op::Clear => {
                queue.clear();
                model.clear();
            }
            Op::Drain(n) => {
                let out: Vec<(u8, i8)> = queue.drain().take(usize::from(n)).collect();
                assert_eq!(out.len(), model.len().min(usize::from(n)));
                out.iter()
                    .for_each(|(k, p)| assert_eq!(model.get(k), Some(p)));
                model.clear();
            }
            Op::Rebuild => {
                let copy = queue.clone();
                assert!(copy == *queue, "a copy is equal");
                *queue = copy;
            }
            Op::PopFirst | Op::PopLast | Op::PopFirstIf(_) | Op::PopLastIf(_) => {
                unreachable!("each target takes from its own ends")
            }
        }
        assert_eq!(queue.len(), model.len());
        assert_eq!(queue.is_empty(), model.is_empty());
        let mut listed: Vec<(u8, i8)> = queue.iter().map(|(&k, &p)| (k, p)).collect();
        listed.sort_unstable();
        assert!(
            listed
                .iter()
                .copied()
                .eq(model.iter().map(|(&k, &p)| (k, p))),
            "{listed:?}"
        );
    }};
}

/// Takes what was popped out of the model, where it must have been, at the end `end`.
pub fn popped(model: &mut Model, out: Option<(u8, i8)>, end: Option<i8>) {
    assert_eq!(out.map(|(_, p)| p), end);
    if let Some((k, p)) = out {
        assert_eq!(model.remove(&k), Some(p));
    }
}

/// Looks every item up, there or not.
#[macro_export]
macro_rules! lookups {
    ($queue:expr, $model:expr) => {
        for k in 0..=u8::MAX {
            assert_eq!($queue.get_priority(&k), $model.get(&k));
            assert_eq!($queue.get(&k), $model.get_key_value(&k));
            assert_eq!($queue.contains(&k), $model.contains_key(&k));
        }
    };
}
