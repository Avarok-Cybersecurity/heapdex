extern crate std;

use super::*;
use alloc::vec::Vec;
use std::collections::hash_map::RandomState;

/// Every slot is found under its own item, and its recorded bucket holds it.
fn check(store: &Store<u64, RandomState>) {
    assert_eq!(store.meta.len(), store.items.len());
    assert_eq!(store.table.len(), store.items.len());
    for (slot, item) in store.items.iter().enumerate() {
        assert_eq!(store.slot_of(item), Some(slot));
        assert_eq!(store.table.get_bucket(store.meta[slot].bucket), Some(&slot));
    }
}

#[test]
fn bucket_cache_survives_growth_tombstones_and_in_place_rehash() {
    let mut store = Store::with_hasher(RandomState::new());
    let mut next = 0u64;
    let mut rng = 0x9e37_79b9_7f4a_7c15u64;
    for round in 0..40_000 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        if store.len() < 300 || rng % 2 == 0 {
            let hash = store.hash_of(&next);
            store.push_new(hash, next);
            next += 1;
        } else {
            let slot = (rng >> 8) as usize % store.len();
            store.swap_remove(slot);
        }
        if round % 997 == 0 {
            check(&store);
            store.swap_slots(0, store.len() - 1);
        }
    }
    check(&store);
    store.reserve(10_000);
    check(&store);
    store.shrink_to_fit();
    check(&store);
    let taken: Vec<u64> = store.items.clone();
    assert_eq!(taken.len(), store.len());
}

#[test]
fn bucket_cache_survives_an_in_place_rehash_after_tombstones() {
    let mut store = Store::with_hasher(RandomState::new());
    let mut next = 0u64;
    let mut push = |store: &mut Store<u64, RandomState>| {
        let hash = store.hash_of(&next);
        store.push_new(hash, next);
        next += 1;
    };
    for _ in 0..1000 {
        push(&mut store);
    }
    while store.table.len() < store.table.capacity() {
        push(&mut store);
    }
    let buckets = store.table.num_buckets();
    while store.len() > store.table.capacity() / 3 {
        store.swap_remove(store.len() / 2);
    }
    for _ in 0..store.table.capacity() {
        push(&mut store);
        check(&store);
        if store.table.num_buckets() != buckets {
            break;
        }
    }
    check(&store);
}
