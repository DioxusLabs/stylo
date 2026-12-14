/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Small core generic types shared across value crates and Typed OM.

use crate::derives::*;
use crate::values::computed::ToComputedValue;
use crate::values::resolved::ToResolvedValue;

/// A generic value for the `position` property.
#[derive(
    Clone,
    Copy,
    Debug,
    Deserialize,
    Eq,
    FromPrimitive,
    Hash,
    MallocSizeOf,
    Parse,
    PartialEq,
    Serialize,
    SpecifiedValueInfo,
    ToComputedValue,
    ToCss,
    ToResolvedValue,
    ToShmem,
    ToTyped,
)]
#[repr(u8)]
#[allow(missing_docs)]
pub enum PositionProperty {
    Static = 0,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

impl PositionProperty {
    /// Is the box absolutely positioned?
    pub fn is_absolutely_positioned(self) -> bool {
        matches!(self, Self::Absolute | Self::Fixed)
    }
}

/// The unit of a `<flex>` value.
pub struct FlexUnit;

impl FlexUnit {
    /// Returns whether the given string is the flex unit.
    #[inline]
    pub fn matches(unit: &str) -> bool {
        unit.eq_ignore_ascii_case("fr")
    }

    /// Returns the flex unit name as a string.
    #[inline]
    pub fn name() -> &'static str {
        "fr"
    }
}

