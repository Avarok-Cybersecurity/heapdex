//! The hash table from an item's hash to its slot.
//!
//! Buckets come in groups of seven ([`group`]); the top bits of a hash name the group an entry
//! belongs to, and a full group sends it on to the next. An entry never moves while the table
//! keeps its size, so each slot remembers its bucket ([`Filed`]): removing or repointing an
//! entry neither probes nor compares anything. The groups' tags lie apart from the slots, so
//! that the part every operation reads stays in the cache longest.

use alloc::vec::Vec;

use self::group::{tag, Group, WIDTH};
use crate::error::TryReserveError;

mod group;

/// The hash a slot is filed under, from [`spread`], and the bucket that holds it.
#[derive(Clone, Copy)]
pub(crate) struct Filed {
    pub(crate) hash: u64,
    bucket: usize,
}

#[derive(Clone)]
pub(crate) struct Index {
    groups: Vec<Group>,
    /// The slot in each bucket: bucket `8 * group + lane`, every eighth one unused.
    slots: Vec<usize>,
}

/// Mixes a hasher's output with a bijection, so that hashes differing only in their low or
/// only in their high bits belong to different groups.
pub(crate) fn spread(hash: u64) -> u64 {
    (hash ^ (hash >> 32)).wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

/// The most entries `groups` groups hold: all but one in each.
fn room(groups: usize) -> usize {
    groups * (WIDTH - 1)
}

/// The groups a table for `entries` needs; none when it would have more buckets than can be
/// counted.
fn groups_for(entries: usize) -> Option<usize> {
    if entries == 0 {
        return Some(0);
    }
    let groups = ((entries - 1) / (WIDTH - 1) + 1).checked_next_power_of_two()?;
    groups.checked_mul(8).map(|_| groups)
}

/// The group a hash belongs to. Shifting in two steps makes one group the group 0.
fn home(hash: u64, groups: usize) -> usize {
    (hash >> 1 >> (63 - groups.trailing_zeros())) as usize
}

/// Takes the first free bucket from the home of `hash` on.
fn place(groups: &mut [Group], hash: u64) -> usize {
    let mut at = home(hash, groups.len());
    loop {
        if let Some(lane) = groups[at].insert(tag(hash)) {
            return at * 8 + lane;
        }
        at = (at + 1) & (groups.len() - 1);
    }
}

impl Index {
    pub(crate) const fn new() -> Self {
        Self {
            groups: Vec::new(),
            slots: Vec::new(),
        }
    }

    pub(crate) fn with_capacity(capacity: usize) -> Self {
        let mut index = Self::new();
        index.reserve(&mut [], capacity);
        index
    }

    pub(crate) fn capacity(&self) -> usize {
        room(self.groups.len())
    }

    /// The slot filed under `hash` for which `matches` is true.
    pub(crate) fn find(&self, hash: u64, mut matches: impl FnMut(usize) -> bool) -> Option<usize> {
        let groups = &self.groups[..];
        if groups.is_empty() {
            return None;
        }
        let mut at = home(hash, groups.len());
        // Counts that stay at their limit may mark every group as passed: one round is enough.
        for _ in 0..groups.len() {
            let group = groups[at];
            for lane in group.with_tag(tag(hash)) {
                let slot = self.slots[at * 8 + lane];
                if matches(slot) {
                    return Some(slot);
                }
            }
            if !group.passed() {
                return None;
            }
            at = (at + 1) & (groups.len() - 1);
        }
        None
    }

    /// Files `slot` under `hash`. The caller has reserved the room.
    pub(crate) fn insert(&mut self, hash: u64, slot: usize) -> Filed {
        let bucket = place(&mut self.groups, hash);
        self.slots[bucket] = slot;
        Filed { hash, bucket }
    }

    pub(crate) fn remove(&mut self, filed: Filed) {
        let last = filed.bucket / 8;
        self.groups[last].remove(filed.bucket % 8);
        let mut at = home(filed.hash, self.groups.len());
        while at != last {
            self.groups[at].unpass();
            at = (at + 1) & (self.groups.len() - 1);
        }
    }

    /// The item of this entry now has the slot `slot`.
    pub(crate) fn repoint(&mut self, filed: Filed, slot: usize) {
        self.slots[filed.bucket] = slot;
    }

    pub(crate) fn clear(&mut self) {
        self.groups.fill(Group::FREE);
    }

    /// Makes room for `additional` entries beside those of `filed`, which are all there are.
    pub(crate) fn reserve(&mut self, filed: &mut [Filed], additional: usize) {
        if additional <= self.capacity() - filed.len() {
            return;
        }
        let count = filed.len().checked_add(additional).and_then(groups_for);
        let count = count.expect("heapdex: capacity overflow");
        self.rebuild(filed, count);
    }

    pub(crate) fn try_reserve(
        &mut self,
        filed: &mut [Filed],
        additional: usize,
    ) -> Result<(), TryReserveError> {
        if additional <= self.capacity() - filed.len() {
            return Ok(());
        }
        let count = filed.len().checked_add(additional).and_then(groups_for);
        // No vector has `usize::MAX` slots: that is the error for a count that does not exist.
        let (mut groups, mut slots) = (Vec::new(), Vec::new());
        slots.try_reserve_exact(count.map_or(usize::MAX, |count| count * 8))?;
        groups.try_reserve_exact(count.unwrap_or(usize::MAX))?;
        *self = Self { groups, slots };
        self.fill(filed, count.unwrap_or(0));
        Ok(())
    }

    pub(crate) fn shrink_to_fit(&mut self, filed: &mut [Filed]) {
        let count = groups_for(filed.len()).unwrap_or(usize::MAX);
        if count < self.groups.len() {
            self.rebuild(filed, count);
        }
    }

    fn rebuild(&mut self, filed: &mut [Filed], count: usize) {
        *self = Self {
            groups: Vec::with_capacity(count),
            slots: Vec::with_capacity(count * 8),
        };
        self.fill(filed, count);
    }

    /// Files every slot again, in `count` groups. The table is empty.
    fn fill(&mut self, filed: &mut [Filed], count: usize) {
        self.groups.resize(count, Group::FREE);
        self.slots.resize(count * 8, 0);
        for (slot, entry) in filed.iter_mut().enumerate() {
            *entry = self.insert(entry.hash, slot);
        }
    }
}

#[cfg(test)]
mod tests;
