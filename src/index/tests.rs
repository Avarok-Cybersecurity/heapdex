extern crate std;

use super::*;
use proptest::prelude::*;
use std::collections::hash_map::DefaultHasher;
use std::hash::Hasher;

/// Hashes whose homes collide on purpose: few distinct top bits, wrapping past the end.
fn crowded() -> impl Strategy<Value = u32> {
    prop_oneof![
        any::<u32>(),
        (0u32..4, 0u32..8).prop_map(|(h, l)| h.wrapping_sub(2) << 29 | l)
    ]
}

#[derive(Clone, Debug)]
enum Op {
    Push(u32),
    Remove(usize),
    Swap(usize, usize),
    Reserve(usize),
    Shrink,
    Clear,
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        8 => crowded().prop_map(Op::Push),
        5 => any::<usize>().prop_map(Op::Remove),
        2 => any::<(usize, usize)>().prop_map(|(a, b)| Op::Swap(a, b)),
        1 => (0usize..40).prop_map(Op::Reserve),
        1 => Just(Op::Shrink),
        1 => Just(Op::Clear),
    ]
}

/// The table against the list it indexes: every slot is in the bucket it remembers and is
/// found under its hash, and every other bucket is free.
fn check(index: &Index, filed: &[Filed]) {
    let filled = index.groups.iter().enumerate();
    let filled = filled.flat_map(|(at, group)| group.filled().map(move |lane| at * 8 + lane));
    let mut filled: Vec<(usize, usize)> = filled
        .map(|b| (index.slots[b / 8][b % 8] as usize, b))
        .collect();
    filled.sort_unstable();
    let remembered: Vec<(usize, usize)> = filed
        .iter()
        .map(|f| f.bucket as usize)
        .enumerate()
        .collect();
    assert_eq!(filled, remembered);
    assert!(index.capacity() >= filed.len());
    for (slot, entry) in filed.iter().enumerate() {
        assert_eq!(index.find(entry.hash, |s| s == slot), Some(slot));
    }
}

proptest! {
    #[test]
    fn every_slot_is_found_after_any_operations(ops in prop::collection::vec(op(), 1..200)) {
        let mut index = Index::new();
        let mut filed: Vec<Filed> = Vec::new();
        for op in ops {
            let n = filed.len();
            match op {
                Op::Push(hash) => {
                    index.reserve(&mut filed, 1);
                    filed.push(index.insert(hash, n));
                }
                Op::Remove(at) if n > 0 => {
                    index.remove(filed[at % n]);
                    if at % n != n - 1 {
                        index.repoint(filed[n - 1], at % n);
                    }
                    filed.swap_remove(at % n);
                }
                Op::Swap(a, b) if n > 0 => {
                    index.repoint(filed[a % n], b % n);
                    index.repoint(filed[b % n], a % n);
                    filed.swap(a % n, b % n);
                }
                Op::Reserve(more) => index.reserve(&mut filed, more),
                Op::Shrink => index.shrink_to_fit(&mut filed),
                Op::Clear if n % 4 == 0 => {
                    index.clear();
                    filed.clear();
                }
                _ => {}
            }
            check(&index, &filed);
        }
        // With everything gone no group may still count an entry as passed on.
        filed.iter().for_each(|&entry| index.remove(entry));
        prop_assert!(!index.groups.iter().any(|group| group.passed()));
    }

    #[test]
    fn the_table_is_the_smallest_that_has_the_room(entries in 1usize..1_000_000) {
        let groups = groups_for(entries).unwrap();
        prop_assert!(room(groups) >= entries);
        prop_assert!(groups == 1 || room(groups / 2) < entries);
    }
}

/// Equal hashes pass one full group more often than its counter can say.
#[test]
#[cfg_attr(miri, ignore = "quadratic, and it has no memory of its own to check")]
fn a_counter_at_its_limit_loses_no_entry() {
    let n = 300 * 7;
    let mut index = Index::new();
    let mut filed = Vec::new();
    index.reserve(&mut [], n);
    for slot in 0..n {
        filed.push(index.insert(5, slot));
    }
    check(&index, &filed);
    while let Some(entry) = filed.pop() {
        index.remove(entry);
        assert_eq!(index.find(5, |slot| slot == filed.len()), None);
        if filed.len() % 97 == 0 {
            check(&index, &filed);
        }
    }
    assert!(index.groups[0].passed());
}

#[test]
fn a_size_that_does_not_exist_is_an_error() {
    assert_eq!(groups_for(usize::MAX), None);
    assert_eq!(groups_for(usize::MAX / 2), None);
    let most = 7 << 28;
    assert_eq!(groups_for(most).map(room), Some(most));
    assert_eq!(groups_for(most + 1), None);
    for more in [usize::MAX, usize::MAX / 2, usize::MAX / 16] {
        assert!(Index::new().try_reserve(&mut [], more).is_err());
    }
}

#[test]
fn an_empty_table_holds_and_finds_nothing() {
    let index = Index::with_capacity(0);
    assert_eq!(index.capacity(), 0);
    assert_eq!(index.find(7, |_| true), None);
}

/// The mean number of groups a lookup reads in a table filled to the brim.
fn mean_probe(hashes: impl Iterator<Item = u64>) -> f64 {
    let hashes: Vec<u32> = hashes.map(spread).collect();
    let mut index = Index::new();
    index.reserve(&mut [], hashes.len());
    let count = index.groups.len();
    let steps = hashes.iter().enumerate().map(|(slot, &hash)| {
        let at = index.insert(hash, slot).bucket as usize / 8;
        (at + count - home(hash, count)) % count + 1
    });
    steps.sum::<usize>() as f64 / hashes.len() as f64
}

/// Hashers that only pass an integer through are common. The cost of a lookup may depend on
/// the pattern of their output, but stays a small constant; unmixed it would be thousands.
#[test]
fn weak_hashers_do_not_pile_up() {
    let n = room(1 << if cfg!(miri) { 5 } else { 11 }) as u64;
    let sip = |i: u64| {
        let mut hasher = DefaultHasher::new();
        hasher.write_u64(i);
        hasher.finish()
    };
    assert!(mean_probe((0..n).map(sip)) < 1.5);
    for shift in 0..50 {
        let mean = mean_probe((0..n).map(|i| i << shift));
        assert!(mean < 2.5, "multiples of 2^{shift}: {mean}");
    }
}
