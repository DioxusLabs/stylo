/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Precomputed-hash map/set types shared across value and engine crates.

use hashbrown::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

/// A hasher implementation that doesn't hash anything, because it expects its
/// input to be a suitable u64 or u32 hash.
#[derive(Default)]
pub struct PrecomputedHasher {
    hash: u64,
    #[cfg(debug_assertions)]
    initialized: bool,
}

/// A simple alias for a hashmap using PrecomputedHasher.
pub type PrecomputedHashMap<K, V> = HashMap<K, V, BuildHasherDefault<PrecomputedHasher>>;

/// A simple alias for a hashset using PrecomputedHasher.
pub type PrecomputedHashSet<K> = HashSet<K, BuildHasherDefault<PrecomputedHasher>>;

impl Hasher for PrecomputedHasher {
    #[inline]
    fn write(&mut self, _: &[u8]) {
        unreachable!(
            "Called into PrecomputedHasher with something that isn't              a u64 or u32"
        )
    }

    #[inline]
    fn write_u32(&mut self, i: u32) {
        #[cfg(debug_assertions)]
        debug_assert!(!self.initialized);
        debug_assert_eq!(self.hash, 0);
        let extended = i as u64;
        self.hash = (extended << 32) | extended;
        #[cfg(debug_assertions)]
        {
            self.initialized = true;
        }
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        #[cfg(debug_assertions)]
        debug_assert!(!self.initialized);
        debug_assert_eq!(self.hash, 0);
        self.hash = i;
        #[cfg(debug_assertions)]
        {
            self.initialized = true;
        }
    }

    #[inline]
    fn finish(&self) -> u64 {
        #[cfg(debug_assertions)]
        debug_assert!(self.initialized);
        self.hash
    }
}
