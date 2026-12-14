//! Animated CSS values re-exported from the split value crates, plus engine `Context`.

pub use stylo_values_core::values::animated::*;
pub use stylo_values_box::values::animated::transform;
pub use stylo_values_position::values::animated::grid;
pub use stylo_values_graphics::values::animated::effects;
pub use stylo_values_graphics::values::animated::svg;
pub use stylo_values_text_ui::values::animated::text;

use crate::properties::ComputedValues;

/// Context for converting to/from animated values.
pub struct Context<'a> {
    /// The computed style we're taking the value from.
    pub style: &'a ComputedValues,
}

impl<'a> Context<'a> {
    /// Produces the concrete 8-byte snapshot for `ToAnimatedValue`.
    #[inline]
    pub fn as_value_context(&self) -> ValueContext {
        ValueContext {
            effective_zoom: self.style.effective_zoom,
            font_size: self.style.get_font().slow_clone_font_size().computed_size(),
        }
    }
}

