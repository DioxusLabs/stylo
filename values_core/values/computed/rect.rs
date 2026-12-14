/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Computed types for CSS borders.

use crate::typed_om::{ToTyped, TypedValue};
use crate::values::computed::length::NonNegativeLengthOrNumber;
use crate::values::generics::rect::Rect;
use thin_vec::ThinVec;

/// A specified rectangle made of four `<length-or-number>` values.
pub type NonNegativeLengthOrNumberRect = Rect<NonNegativeLengthOrNumber>;

impl crate::values::generics::rect::RectToTyped for NonNegativeLengthOrNumber {
    fn rect_to_typed(_rect: &Rect<Self>, _dest: &mut ThinVec<TypedValue>) -> Result<(), ()> {
        Err(())
    }
}

impl crate::values::animated::Animate for crate::values::computed::ClipRect {
    #[inline]
    fn animate(
        &self,
        other: &Self,
        procedure: crate::values::animated::Procedure,
    ) -> Result<Self, ()> {
        use crate::values::computed::LengthOrAuto;
        let animate_component = |this: &LengthOrAuto, other: &LengthOrAuto| {
            let result = this.animate(other, procedure)?;
            if let crate::values::animated::Procedure::Interpolate { .. } = procedure {
                return Ok(result);
            }
            if result.is_auto() {
                return Err(());
            }
            Ok(result)
        };
        Ok(Self {
            top: animate_component(&self.top, &other.top)?,
            right: animate_component(&self.right, &other.right)?,
            bottom: animate_component(&self.bottom, &other.bottom)?,
            left: animate_component(&self.left, &other.left)?,
        })
    }
}
