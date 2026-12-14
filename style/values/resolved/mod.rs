//! Resolved CSS values re-exported from the split value crates, plus engine `Context`.

pub use stylo_values_core::values::resolved::*;
pub use stylo_values_position::values::resolved::counters;
pub use stylo_values_text_ui::values::resolved::animation;

use crate::properties::{ComputedValues, LonghandId, PropertyId};
use crate::values::computed;
#[cfg(feature = "gecko")]
use crate::device::Device;

/// Information needed to resolve a computed value into a resolved value.
pub struct Context<'a> {
    /// The style we're resolving for. This is useful to resolve currentColor.
    pub style: &'a ComputedValues,
    /// The device / document we're resolving style for. Useful to do font metrics stuff needed for
    /// line-height.
    #[cfg(feature = "gecko")]
    pub device: &'a Device,
    /// The element-specific information to resolve the value.
    #[cfg(feature = "gecko")]
    pub element_info: ResolvedElementInfo<'a>,
    /// The property we're resolving the value for over-all (might be a shorthand, or a custom property).
    pub for_property: PropertyId,
    /// The current (physical) longhand we're resolving the value for. Guaranteed to be `Some()`
    /// inside `ToResolvedValue` implementations.
    pub current_longhand: Option<LonghandId>,
}

impl<'a> crate::values::context::ResolvedContextHost for Context<'a> {
    fn current_color(&self) -> &crate::color::AbsoluteColor {
        self.style.get_inherited_text().get_color()
    }

    fn font_size(&self) -> crate::values::computed::CSSPixelLength {
        self.style.get_font().slow_clone_font_size().computed_size()
    }

    fn border_style_is_none_or_hidden(&self, longhand: LonghandId) -> bool {
        match longhand {
            LonghandId::BorderTopWidth => self.style.get_border_top_style().none_or_hidden(),
            LonghandId::BorderRightWidth => self.style.get_border_right_style().none_or_hidden(),
            LonghandId::BorderBottomWidth => self.style.get_border_bottom_style().none_or_hidden(),
            LonghandId::BorderLeftWidth => self.style.get_border_left_style().none_or_hidden(),
            _ => {
                debug_assert!(false, "Expected a physical border-width longhand");
                false
            },
        }
    }

    fn has_initial_animation_timeline(&self) -> bool {
        self.style.get_ui().has_initial_animation_timeline()
    }
}

impl<'a> Context<'a> {
    /// Produces a zero-cost `ValueContext` reading only inline fields on `ComputedValues`.
    #[inline]
    pub fn as_value_context(&self) -> ValueContext<'_> {
        let (is_before_or_after_pseudo, is_marker_pseudo) = match self.style.pseudo() {
            Some(ref pseudo) => (pseudo.is_before_or_after(), pseudo.is_marker()),
            None => (false, false),
        };
        ValueContext {
            effective_zoom: self.style.effective_zoom,
            for_property: &self.for_property,
            current_longhand: self.current_longhand,
            is_before_or_after_pseudo,
            is_marker_pseudo,
            host: self,
        }
    }
}


stylo_values_core::trivial_to_resolved_value!(crate::custom_properties::VariableValue);
