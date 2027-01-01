extern crate std;

use super::*;
use std::collections::hash_map::RandomState;

/// Every slot is found under its own item, and its recorded hash is that item's.
fn check(store: &Store<u64, RandomState>) {
    assert_eq!(store.filed.len(), store.items.len());
    for (slot, item) in store.items.iter().enumerate() {
        assert_eq!(store.slot_of(item), Some(slot));
        assert_eq!(store.filed[slot].hash, store.hash_of(item));
    }
}

#[test]
fn slots_are_found_after_growth_removal_and_shrinking() {
    let mut store = Store::with_hasher(RandomState::new());
    let mut next = 0u64;
    let mut rng = 0x9e37_79b9_7f4a_7c15u64;
    for round in 0..if cfg!(miri) { 2_000 } else { 40_000 } {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        if store.len() < 300 || rng % 2 == 0 {
            let hash = store.hash_of(&next);
            store.push_new(hash, next);
            next += 1;
        } else {
            let slot = (rng >> 8) as usize % store.len();
            let removed = store.swap_remove(slot);
            assert_eq!(store.slot_of(&removed), None);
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
}
