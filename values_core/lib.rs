/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Core CSS value types, snapshot-struct `Context`s, parser context, and pure property IDs.

#[allow(clippy::single_component_path_imports)]
pub use cssparser;

#[macro_use]
extern crate bitflags;
#[macro_use]
extern crate log;
#[macro_use]
extern crate serde;
#[cfg(feature = "servo")]
#[macro_use]
extern crate stylo_atoms;
#[macro_use]
extern crate static_assertions;

pub use servo_arc;

#[macro_use]
pub mod macros;

pub mod derives {
    pub use derive_more::{Add, AddAssign, Deref, DerefMut, From};
    pub use malloc_size_of_derive::MallocSizeOf;
    pub use num_derive::FromPrimitive;
    pub use style_derive::{
        Animate, ComputeSquaredDistance, Parse, SpecifiedValueInfo, ToAnimatedValue,
        ToAnimatedZero, ToComputedValue, ToCss, ToResolvedValue, ToTyped,
    };
    pub use to_shmem_derive::ToShmem;
}

pub mod bezier;
pub mod color;
pub mod computed_value_flags;
pub mod counter_style;
pub mod error_reporting;
pub mod font_metrics;
#[allow(missing_docs)]
pub mod logical_geometry;
pub mod parser;
pub mod piecewise_linear;
pub mod prefs;
pub mod properties;
pub mod rule_tree;
pub mod selector_map;
pub mod shared_lock;
pub mod str;
pub mod stylesheets;
pub mod substitution;
pub mod typed_om;
pub mod url;
pub mod use_counters;

#[macro_use]
#[allow(non_camel_case_types)]
pub mod values;

pub mod context {
    pub use selectors::context::QuirksMode;
}

#[cfg(feature = "servo")]
pub use stylo_atoms::Atom;

#[cfg(feature = "servo")]
#[allow(missing_docs)]
pub type LocalName = crate::values::GenericAtomIdent<web_atoms::LocalNameStaticSet>;
#[cfg(feature = "servo")]
#[allow(missing_docs)]
pub type Namespace = crate::values::GenericAtomIdent<web_atoms::NamespaceStaticSet>;
#[cfg(feature = "servo")]
#[allow(missing_docs)]
pub type Prefix = crate::values::GenericAtomIdent<web_atoms::PrefixStaticSet>;

pub use style_traits::arc_slice::ArcSlice;
pub use style_traits::owned_array::OwnedArray;
pub use style_traits::owned_slice::OwnedSlice;
pub use style_traits::owned_str::OwnedStr;

#[cfg(feature = "servo")]
use stylo_atoms::Atom as WeakAtom;

/// Extension methods for selectors::attr::CaseSensitivity
pub trait CaseSensitivityExt {
    /// Return whether two atoms compare equal according to this case sensitivity.
    fn eq_atom(self, a: &WeakAtom, b: &WeakAtom) -> bool;
}

impl CaseSensitivityExt for selectors::attr::CaseSensitivity {
    #[inline]
    fn eq_atom(self, a: &WeakAtom, b: &WeakAtom) -> bool {
        match self {
            selectors::attr::CaseSensitivity::CaseSensitive => a == b,
            selectors::attr::CaseSensitivity::AsciiCaseInsensitive => a.eq_ignore_ascii_case(b),
        }
    }
}

/// A trait similar to num_traits::Zero, without requiring `Add`.
pub trait Zero {
    /// Returns the zero value.
    fn zero() -> Self;

    /// Returns whether this value is zero.
    fn is_zero(&self) -> bool;
}

impl<T> Zero for T
where
    T: num_traits::Zero,
{
    fn zero() -> Self {
        <Self as num_traits::Zero>::zero()
    }

    fn is_zero(&self) -> bool {
        <Self as num_traits::Zero>::is_zero(self)
    }
}

/// A trait implementing a function to tell if the number is zero without a percent.
pub trait ZeroNoPercent {
    /// So, `0px` should return `true`, but `0%` or `1px` should return `false`.
    fn is_zero_no_percent(&self) -> bool;
}

/// A trait similar to num_traits::One, without requiring `Mul`.
pub trait One {
    /// Returns the one value.
    fn one() -> Self;

    /// Returns whether this value is one.
    fn is_one(&self) -> bool;
}

impl<T> One for T
where
    T: num_traits::One + PartialEq,
{
    fn one() -> Self {
        <Self as num_traits::One>::one()
    }

    fn is_one(&self) -> bool {
        *self == One::one()
    }
}

/// An allocation error.
#[derive(Debug)]
pub struct AllocErr;

impl From<smallvec::CollectionAllocErr> for AllocErr {
    #[inline]
    fn from(_: smallvec::CollectionAllocErr) -> Self {
        Self
    }
}

impl From<std::collections::TryReserveError> for AllocErr {
    #[inline]
    fn from(_: std::collections::TryReserveError) -> Self {
        Self
    }
}

impl From<hashbrown::TryReserveError> for AllocErr {
    #[inline]
    fn from(_: hashbrown::TryReserveError) -> Self {
        Self
    }
}

/// A hash map using the Fx hasher.
pub type FxHashMap<K, V> = hashbrown::HashMap<K, V, rustc_hash::FxBuildHasher>;

/// A hash set using the Fx hasher.
pub type FxHashSet<T> = hashbrown::HashSet<T, rustc_hash::FxBuildHasher>;

#[cfg(feature = "servo")]
impl From<Atom> for LocalName {
    #[inline]
    fn from(name: Atom) -> Self {
        name.as_str().into()
    }
}
