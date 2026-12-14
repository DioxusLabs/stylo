/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Animated types for CSS values related to effects.

use crate::values::animated::color::Color;
use crate::values::computed::length::Length;
use crate::values::computed::url::ComputedUrl;
use crate::values::computed::{Angle, NonNegativeLength, Number};
use crate::values::generics::effects::Filter as GenericFilter;
use crate::values::generics::effects::SimpleShadow as GenericSimpleShadow;

/// An animated value for the `drop-shadow()` filter.
pub type AnimatedSimpleShadow = GenericSimpleShadow<Color, Length, NonNegativeLength>;

/// An animated value for a single `filter`.
pub type AnimatedFilter = GenericFilter<Angle, Number, Length, AnimatedSimpleShadow, ComputedUrl>;

impl crate::values::animated::Animate for AnimatedFilter {
    fn animate(
        &self,
        other: &Self,
        procedure: crate::values::animated::Procedure,
    ) -> Result<Self, ()> {
        use GenericFilter as Filter;
        use crate::values::animated::animate_multiplicative_factor;
        match (self, other) {
            (Filter::Blur(this), Filter::Blur(other)) => {
                Ok(Filter::Blur(this.animate(other, procedure)?))
            },
            (Filter::DropShadow(this), Filter::DropShadow(other)) => {
                Ok(Filter::DropShadow(this.animate(other, procedure)?))
            },
            (Filter::Grayscale(this), Filter::Grayscale(other)) => {
                Ok(Filter::Grayscale(this.animate(other, procedure)?))
            },
            (Filter::HueRotate(this), Filter::HueRotate(other)) => {
                Ok(Filter::HueRotate(this.animate(other, procedure)?))
            },
            (Filter::Invert(this), Filter::Invert(other)) => {
                Ok(Filter::Invert(this.animate(other, procedure)?))
            },
            (Filter::Sepia(this), Filter::Sepia(other)) => {
                Ok(Filter::Sepia(this.animate(other, procedure)?))
            },
            (&Filter::Brightness(this), &Filter::Brightness(other)) => {
                Ok(Filter::Brightness(animate_multiplicative_factor(this.0, other.0, procedure)?.into()))
            },
            (&Filter::Contrast(this), &Filter::Contrast(other)) => {
                Ok(Filter::Contrast(animate_multiplicative_factor(this.0, other.0, procedure)?.into()))
            },
            (&Filter::Opacity(this), &Filter::Opacity(other)) => {
                Ok(Filter::Opacity(animate_multiplicative_factor(this.0, other.0, procedure)?.into()))
            },
            (&Filter::Saturate(this), &Filter::Saturate(other)) => {
                Ok(Filter::Saturate(animate_multiplicative_factor(this.0, other.0, procedure)?.into()))
            },
            _ => Err(()),
        }
    }
}

impl crate::values::animated::ToAnimatedZero for AnimatedFilter {
    fn to_animated_zero(&self) -> Result<Self, ()> {
        use GenericFilter as Filter;
        match *self {
            Filter::Blur(ref this) => Ok(Filter::Blur(this.to_animated_zero()?)),
            Filter::DropShadow(ref this) => Ok(Filter::DropShadow(this.to_animated_zero()?)),
            Filter::Grayscale(ref this) => Ok(Filter::Grayscale(this.to_animated_zero()?)),
            Filter::HueRotate(ref this) => Ok(Filter::HueRotate(this.to_animated_zero()?)),
            Filter::Invert(ref this) => Ok(Filter::Invert(this.to_animated_zero()?)),
            Filter::Sepia(ref this) => Ok(Filter::Sepia(this.to_animated_zero()?)),
            Filter::Brightness(_) => Ok(Filter::Brightness(1.0.into())),
            Filter::Contrast(_) => Ok(Filter::Contrast(1.0.into())),
            Filter::Opacity(_) => Ok(Filter::Opacity(1.0.into())),
            Filter::Saturate(_) => Ok(Filter::Saturate(1.0.into())),
            _ => Err(()),
        }
    }
}
