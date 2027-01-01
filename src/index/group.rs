//! The tags of seven buckets and a counter in one word.
//!
//! Each of the seven low bytes is the tag of a bucket: 0 when free, otherwise the top bit and
//! seven bits of the hash. The eighth byte counts the entries that belong here but found the
//! group full and went on, so a lookup knows where to stop and a removal leaves nothing
//! behind. Integer arithmetic compares the seven tags at once.

/// Buckets in a group.
pub(super) const WIDTH: usize = 7;

const LOW: u64 = 0x0001_0101_0101_0101;
const HIGH: u64 = 0x0080_8080_8080_8080;
const PASSED: u32 = 56;

#[derive(Clone, Copy)]
pub(super) struct Group(u64);

/// The tag of an entry with this hash.
pub(super) fn tag(hash: u64) -> u64 {
    (hash >> 32) & 0x7f | 0x80
}

/// The lanes whose tags are marked in a mask, lowest first.
pub(super) struct Lanes(u64);

impl Iterator for Lanes {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        if self.0 == 0 {
            return None;
        }
        let lane = (self.0.trailing_zeros() / 8) as usize;
        self.0 &= self.0 - 1;
        Some(lane)
    }
}

impl Group {
    pub(super) const FREE: Self = Self(0);

    /// The lanes filed under `tag`. A lane whose tag differs in its lowest bit may be among
    /// them, a free one never.
    pub(super) fn with_tag(self, tag: u64) -> Lanes {
        let differs = self.0 ^ tag.wrapping_mul(LOW);
        Lanes(differs.wrapping_sub(LOW) & !differs & HIGH)
    }

    /// Whether an entry that belongs here or before had to go on to the next group.
    pub(super) fn passed(self) -> bool {
        self.0 >> PASSED != 0
    }

    /// Takes a free lane for `tag`; counts a passing entry when there is none.
    pub(super) fn insert(&mut self, tag: u64) -> Option<usize> {
        let lane = Lanes(!self.0 & HIGH).next();
        match lane {
            Some(lane) => self.0 |= tag << (8 * lane),
            None if self.0 >> PASSED < 0xff => self.0 += 1 << PASSED,
            None => {}
        }
        lane
    }

    pub(super) fn remove(&mut self, lane: usize) {
        self.0 &= !(0xff << (8 * lane));
    }

    /// An entry that had passed is gone. A full count is no longer exact, so it stays.
    pub(super) fn unpass(&mut self) {
        if self.0 >> PASSED < 0xff {
            self.0 -= 1 << PASSED;
        }
    }

    #[cfg(test)]
    pub(super) fn filled(self) -> Lanes {
        Lanes(self.0 & HIGH)
    }
}
