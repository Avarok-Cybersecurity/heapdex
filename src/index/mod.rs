//! The hash table from an item's hash to its slot.
//!
//! Buckets come in groups of seven ([`group`]); the top bits of a hash name the group an entry
//! belongs to, and a full group sends it on to the next. An entry never moves while the table
//! keeps its size, so each slot remembers its bucket ([`Filed`]): removing or repointing an
//! entry neither probes nor compares anything. The groups' tags lie apart from the slots, so
//! that the part every operation reads stays in the cache longest.

use alloc::vec::Vec;

use self::group::{tag, Group};
use crate::error::TryReserveError;

mod group;

/// The hash a slot is filed under, from [`spread`], and the bucket that holds it.
#[derive(Clone, Copy)]
pub(crate) struct Filed {
    pub(crate) hash: u32,
    bucket: u32,
}

#[derive(Clone)]
pub(crate) struct Index {
    groups: Vec<Group>,
    /// The slots of each group: bucket `8 * group + lane`, every eighth one unused.
    slots: Vec<[u32; 8]>,
}

/// The most entries a table takes for each of its groups, on average. With four of the seven
/// buckets used, few groups are ever full, so nearly every lookup ends where it began.
const FILL: usize = 4;

/// Mixes a hasher's output with a bijection, so that hashes differing only in their low or
/// only in their high bits belong to different groups.
pub(crate) fn spread(hash: u64) -> u32 {
    ((hash ^ (hash >> 32)).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32) as u32
}

/// The most entries `groups` groups hold.
fn room(groups: usize) -> usize {
    groups * FILL
}

/// The groups a table for `entries` needs; none when there is no such table.
///
/// From seven entries on, the room is seven times a power of two: growth doubles it at the sizes
/// where hashbrown grows, so neither is ever a step behind the other. A slot number has 32 bits.
fn groups_for(entries: usize) -> Option<usize> {
    if entries <= FILL {
        return Some(entries.min(1));
    }
    let entries = ((entries - 1) / 7 + 1)
        .checked_next_power_of_two()?
        .checked_mul(7)?;
    let groups = (entries - 1) / FILL + 1;
    u32::try_from(groups.checked_mul(8)?).ok().map(|_| groups)
}

/// The group a hash belongs to: the top half of the hash as a fraction of all groups.
fn home(hash: u32, groups: usize) -> usize {
    ((u64::from(hash) * groups as u64) >> 32) as usize
}

/// The group after `at`, the first one after the last.
fn after(at: usize, groups: usize) -> usize {
    if at + 1 == groups {
        0
    } else {
        at + 1
    }
}

/// Takes the first free bucket from the home of `hash` on.
fn place(groups: &mut [Group], hash: u32) -> usize {
    let mut at = home(hash, groups.len());
    loop {
        if let Some(lane) = groups[at].insert(tag(hash)) {
            return at * 8 + lane;
        }
        at = after(at, groups.len());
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
    pub(crate) fn find(&self, hash: u32, mut matches: impl FnMut(usize) -> bool) -> Option<usize> {
        let groups = &self.groups[..];
        if groups.is_empty() {
            return None;
        }
        let mut at = home(hash, groups.len());
        // Counts that stay at their limit may mark every group as passed: one round is enough.
        for _ in 0..groups.len() {
            let group = groups[at];
            // Copying all eight starts the read before the tags have said which one is wanted: when
            // neither is in the cache, the two are fetched at once instead of one after the other.
            let slots = self.slots[at];
            for lane in group.with_tag(tag(hash)) {
                let slot = slots[lane] as usize;
                if matches(slot) {
                    return Some(slot);
                }
            }
            if !group.passed() {
                return None;
            }
            at = after(at, groups.len());
        }
        None
    }

    /// Files `slot` under `hash`. The caller has reserved the room.
    pub(crate) fn insert(&mut self, hash: u32, slot: usize) -> Filed {
        let bucket = place(&mut self.groups, hash);
        self.slots[bucket / 8][bucket % 8] = slot as u32;
        Filed {
            hash,
            bucket: bucket as u32,
        }
    }

    pub(crate) fn remove(&mut self, filed: Filed) {
        let last = filed.bucket as usize / 8;
        self.groups[last].remove(filed.bucket as usize % 8);
        let mut at = home(filed.hash, self.groups.len());
        while at != last {
            self.groups[at].unpass();
            at = after(at, self.groups.len());
        }
    }

    /// The item of this entry now has the slot `slot`.
    pub(crate) fn repoint(&mut self, filed: Filed, slot: usize) {
        let bucket = filed.bucket as usize;
        self.slots[bucket / 8][bucket % 8] = slot as u32;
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
        slots.try_reserve_exact(count.unwrap_or(usize::MAX))?;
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
            slots: Vec::with_capacity(count),
        };
        self.fill(filed, count);
    }

    /// Files every slot again, in `count` groups. The table is empty.
    fn fill(&mut self, filed: &mut [Filed], count: usize) {
        self.groups.resize(count, Group::FREE);
        self.slots.resize(count, [0; 8]);
        for (slot, entry) in filed.iter_mut().enumerate() {
            *entry = self.insert(entry.hash, slot);
        }
    }
}

#[cfg(test)]
mod tests;
