/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Data-only snapshot contexts for CSS value conversions (`ToComputedValue`,
//! `ToResolvedValue`, `ToAnimatedValue`).
//!
//! Keeping hot cascade state in concrete snapshot structs and rare queries
//! behind a cold `&dyn ComputeContextHost` breaks the circular dependency
//! between `values/` and `properties/` (`StyleBuilder`, `ComputedValues`,
//! `Device`, `Stylist`).

use crate::color::AbsoluteColor;
use crate::computed_value_flags::ComputedValueFlags;
use crate::context::QuirksMode;
use crate::font_metrics::{FontMetrics, FontMetricsOrientation, QueryFontMetricsFlags};
use crate::logical_geometry::{LogicalSize, WritingMode};
use crate::properties::{LonghandId, PropertyId};
use crate::rule_tree::CascadeLevel;
use crate::values::computed::{CSSPixelLength, NonNegativeLength, Zoom};
use crate::values::specified::color::{ColorSchemeFlags, SystemColor};
use crate::values::specified::length::{FontBaseSize, LineHeightBase, ViewportVariant};
use crate::values::specified::random::RandomCacheKey;
use app_units::Au;
use euclid::default::Size2D;
use std::cell::{Cell, RefCell};
use style_traits::dom::OpaqueNode;

/// Compact computed/used font-size pair needed for font-relative length units
/// (`em`, `ex`, `ch`, `cap`, `ic`, `rem`, `lh`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontSizeMetrics {
    /// The computed font-size (accounts for text-zoom).
    pub computed_size: NonNegativeLength,
    /// The actual used font-size (after min-font-size constraints, etc.).
    pub used_size: NonNegativeLength,
}

impl FontSizeMetrics {
    /// Returns the computed font size.
    #[inline]
    pub fn computed_size(&self) -> CSSPixelLength {
        self.computed_size.0
    }

    /// Returns the used font size.
    #[inline]
    pub fn used_size(&self) -> CSSPixelLength {
        self.used_size.0
    }

    /// Applies effective zoom to both computed and used sizes.
    #[inline]
    pub fn zoom(&self, zoom: Zoom) -> Self {
        Self {
            computed_size: NonNegativeLength::new(zoom.zoom(self.computed_size.px())),
            used_size: NonNegativeLength::new(zoom.zoom(self.used_size.px())),
        }
    }
}

/// Which root font metric is requested by a cold `r*` length unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootFontMetricUnit {
    /// `rex`
    Ex,
    /// `rch`
    Ch,
    /// `rcap`
    Cap,
    /// `ric`
    Ic,
    /// `rlh`
    Lh,
}

/// The conditions for caching and matching a style in the rule cache.
#[derive(Clone, Debug, Default)]
pub struct RuleCacheConditions {
    /// Whether the reset style is uncacheable.
    pub uncacheable: bool,
    /// Font-size dependency, if any.
    pub font_size: Option<NonNegativeLength>,
    /// Line-height dependency, if any.
    pub line_height: Option<NonNegativeLength>,
    /// Writing-mode dependency, if any.
    pub writing_mode: Option<WritingMode>,
    /// Color-scheme dependency, if any.
    pub color_scheme: Option<ColorSchemeFlags>,
    /// Shared parent dependency for `sibling-count()`.
    pub sibling_count_parent: Option<OpaqueNode>,
}

impl RuleCacheConditions {
    /// Sets the style as depending in the font-size value.
    #[inline]
    pub fn set_font_size_dependency(&mut self, font_size: NonNegativeLength) {
        debug_assert!(self.font_size.is_none_or(|f| f == font_size));
        self.font_size = Some(font_size);
    }

    /// Sets the style as depending in the line-height value.
    #[inline]
    pub fn set_line_height_dependency(&mut self, line_height: NonNegativeLength) {
        debug_assert!(self.line_height.is_none_or(|l| l == line_height));
        self.line_height = Some(line_height);
    }

    /// Sets the style as depending in the color-scheme property value.
    #[inline]
    pub fn set_color_scheme_dependency(&mut self, color_scheme: ColorSchemeFlags) {
        debug_assert!(self.color_scheme.is_none_or(|cs| cs == color_scheme));
        self.color_scheme = Some(color_scheme);
    }

    /// Sets the style as depending on sharing a common parent, for `sibling-count()`.
    #[inline]
    pub fn set_sibling_count_parent_dependency(&mut self, parent: OpaqueNode) {
        debug_assert!(self.sibling_count_parent.is_none_or(|n| n == parent));
        self.sibling_count_parent = Some(parent);
    }

    /// Sets the style as uncacheable.
    #[inline]
    pub fn set_uncacheable(&mut self) {
        self.uncacheable = true;
    }

    /// Sets the style as depending in the writing-mode value `writing_mode`.
    #[inline]
    pub fn set_writing_mode_dependency(&mut self, writing_mode: WritingMode) {
        debug_assert!(self.writing_mode.is_none_or(|wm| wm == writing_mode));
        self.writing_mode = Some(writing_mode);
    }

    /// Returns whether the current style's reset properties are cacheable.
    #[inline]
    pub fn cacheable(&self) -> bool {
        !self.uncacheable
    }
}

/// Result of a container size query, in physical coordinates.
#[derive(Copy, Clone, Default, Debug)]
pub struct ContainerSizeQueryResult {
    /// Container width if known.
    pub width: Option<Au>,
    /// Container height if known.
    pub height: Option<Au>,
}

impl ContainerSizeQueryResult {
    fn get_viewport_size(context: &ComputeValueContext) -> Size2D<Au> {
        context.viewport_size_for_viewport_unit_resolution(ViewportVariant::Small)
    }

    fn get_logical_viewport_size(context: &ComputeValueContext) -> LogicalSize<Au> {
        LogicalSize::from_physical(
            context.snapshot.writing_mode,
            Self::get_viewport_size(context),
        )
    }

    /// Get the inline-size of the query container.
    pub fn get_container_inline_size(&self, context: &ComputeValueContext) -> Au {
        if context.snapshot.writing_mode.is_horizontal() {
            if let Some(w) = self.width {
                return w;
            }
        } else if let Some(h) = self.height {
            return h;
        }
        Self::get_logical_viewport_size(context).inline
    }

    /// Get the block-size of the query container.
    pub fn get_container_block_size(&self, context: &ComputeValueContext) -> Au {
        if context.snapshot.writing_mode.is_horizontal() {
            self.get_container_height(context)
        } else {
            self.get_container_width(context)
        }
    }

    /// Get the width of the query container.
    pub fn get_container_width(&self, context: &ComputeValueContext) -> Au {
        if let Some(w) = self.width {
            return w;
        }
        Self::get_viewport_size(context).width
    }

    /// Get the height of the query container.
    pub fn get_container_height(&self, context: &ComputeValueContext) -> Au {
        if let Some(h) = self.height {
            return h;
        }
        Self::get_viewport_size(context).height
    }

    /// Merge the result of a subsequent lookup, preferring the initial result.
    pub fn merge(self, new_result: Self) -> Self {
        let mut result = self;
        if let Some(width) = new_result.width {
            result.width.get_or_insert(width);
        }
        if let Some(height) = new_result.height {
            result.height.get_or_insert(height);
        }
        result
    }

    /// Returns whether both dimensions are known.
    pub fn is_complete(&self) -> bool {
        self.width.is_some() && self.height.is_some()
    }
}

/// Concrete data-only snapshot of hot style-builder / device state, kept in sync
/// inside the engine's cascade context whenever a prioritary property changes.
#[derive(Clone, Copy, Debug)]
pub struct ComputeSnapshot {
    /// Current effective zoom.
    pub effective_zoom: Zoom,
    /// Effective zoom for inherited zoom-dependent properties.
    pub effective_zoom_for_inheritance: Zoom,
    /// Current writing mode.
    pub writing_mode: WritingMode,
    /// Current color-scheme flags.
    pub color_scheme: ColorSchemeFlags,
    /// Whether the element being styled is the root element.
    pub is_root_element: bool,
    /// Whether text-zoom is enabled on the current font style.
    pub text_zoom_enabled: bool,
    /// Whether chrome rules are enabled on the document.
    pub chrome_rules_enabled: bool,
    /// Whether the current color-scheme resolves to dark on the device.
    pub is_dark_color_scheme: bool,
    /// Whether the inherited writing-mode property is `horizontal-tb`.
    pub writing_mode_is_horizontal_tb: bool,
    /// Whether the inherited writing mode is bidi LTR (for `text-align: match-parent`).
    pub inherited_writing_mode_is_bidi_ltr: bool,
    /// Current element's font-size metrics.
    pub current_font_size: FontSizeMetrics,
    /// Parent element's font-size metrics.
    pub parent_font_size: FontSizeMetrics,
    /// Device root font size (unzoomed).
    pub root_font_size: CSSPixelLength,
    /// Device pixel ratio.
    pub device_pixel_ratio: f32,
    /// App units per device pixel.
    pub app_units_per_device_pixel: i32,
    /// Parent element's computed `color` property.
    pub parent_color: AbsoluteColor,
}

/// Cold dynamic-dispatch interface for rare CSS value queries that need access
/// to `Device`, `ElementContext`, `ContainerSizeQuery`, or full `StyleBuilder`.
pub trait ComputeContextHost {
    /// Queries font metrics (`ex`, `ch`, `cap`, `ic`, `font-size-adjust`).
    fn query_font_metrics(
        &self,
        base_size: FontBaseSize,
        orientation: FontMetricsOrientation,
        flags: QueryFontMetricsFlags,
    ) -> FontMetrics;

    /// Evaluates the lazy container size query (`cqw`, `cqh`, `cqi`, `cqb`).
    fn get_container_size_query(&self) -> ContainerSizeQueryResult;

    /// Returns viewport dimensions for viewport units (`vw`, `vh`, `dvh`, ...).
    fn viewport_size_for_viewport_unit_resolution(&self, variant: ViewportVariant) -> Size2D<Au>;

    /// Computes line-height for `lh` / `rlh` units.
    fn calc_line_height(
        &self,
        line_height_base: LineHeightBase,
        use_default_style: bool,
    ) -> NonNegativeLength;

    /// Returns a root font metric (`rex`, `rch`, `rcap`, `ric`, `rlh`).
    fn root_font_metric(&self, unit: RootFontMetricUnit) -> CSSPixelLength;

    /// Resolves a CSS system color for the given color scheme.
    fn system_color(&self, color: SystemColor, scheme: ColorSchemeFlags) -> AbsoluteColor;

    /// Returns the document body text color (used for quirks/default colors).
    fn body_text_color(&self) -> AbsoluteColor;

    /// Applies device text-zoom to a font size (only called when `text_zoom_enabled`).
    fn zoom_text(&self, size: CSSPixelLength) -> CSSPixelLength;

    /// Checks whether the device supports an `image-set()` MIME type.
    fn is_supported_mime_type(&self, mime_type: &str) -> bool;

    /// Returns the base font size for the current font family's generic family.
    fn font_keyword_base_size(&self) -> CSSPixelLength;

    /// Returns the parent font-weight numeric value (for `bolder` / `lighter`).
    fn parent_font_weight_float(&self) -> f32;

    /// Returns the parent font-size keyword info as `(kw_u8, factor, offset)`.
    fn parent_font_keyword_info_raw(&self) -> (u8, f32, CSSPixelLength);

    /// Returns `(parent_math_depth, parent_math_style_is_compact)`.
    fn parent_math_info(&self) -> (i8, bool);

    /// Returns the parent `text-align` keyword discriminant (`u8`).
    fn parent_text_align_u8(&self) -> u8;

    /// Evaluates `sibling-count()`.
    fn query_sibling_count(&self) -> u32;

    /// Evaluates `sibling-index()`.
    fn query_sibling_index(&self) -> u32;

    /// Computes the deterministic PRNG base value for `random()`.
    fn random_base_value(&self, key: &RandomCacheKey) -> f32;
}

/// Snapshot-backed context passed to `ToComputedValue::to_computed_value`.
pub struct ComputeValueContext<'cx, 'a> {
    /// Borrowed concrete snapshot of hot cascade/device fields.
    pub snapshot: &'cx ComputeSnapshot,
    /// Quirks mode of the document.
    pub quirks_mode: QuirksMode,
    /// Current shadow-tree cascade scope.
    pub scope: CascadeLevel,
    /// Whether evaluating a media query.
    pub in_media_query: bool,
    /// Whether evaluating a container query.
    pub in_container_query: bool,
    /// Whether computing a non-inherited property.
    pub for_non_inherited_property: bool,
    /// Whether computing a SMIL animation value.
    pub for_smil_animation: bool,
    /// Mutable rule-cache condition recorder.
    pub rule_cache_conditions: &'cx RefCell<&'a mut RuleCacheConditions>,
    /// Mutable computed-value flags cell on the style builder.
    pub flags: &'cx Cell<ComputedValueFlags>,
    /// Cold trait-object host for rare queries.
    pub host: &'cx dyn ComputeContextHost,
}

impl<'cx, 'a> ComputeValueContext<'cx, 'a> {
    /// Adds a flag to the style builder's `ComputedValueFlags`.
    #[inline]
    pub fn add_flags(&self, flag: ComputedValueFlags) {
        self.flags.set(self.flags.get() | flag);
    }

    /// Whether the element being styled is the root element.
    #[inline]
    pub fn is_root_element(&self) -> bool {
        self.snapshot.is_root_element
    }

    /// The current tree scope.
    #[inline]
    pub fn current_scope(&self) -> CascadeLevel {
        self.scope
    }

    /// Whether evaluating a media or container query.
    #[inline]
    pub fn in_media_or_container_query(&self) -> bool {
        self.in_media_query || self.in_container_query
    }

    /// Apply text-zoom if enabled (hot inline branch, cold host call only if enabled).
    #[inline]
    pub fn maybe_zoom_text(&self, size: CSSPixelLength) -> CSSPixelLength {
        if self.snapshot.text_zoom_enabled {
            self.host.zoom_text(size)
        } else {
            size
        }
    }

    /// Queries font metrics (cold).
    #[inline]
    pub fn query_font_metrics(
        &self,
        base_size: FontBaseSize,
        orientation: FontMetricsOrientation,
        flags: QueryFontMetricsFlags,
    ) -> FontMetrics {
        self.host.query_font_metrics(base_size, orientation, flags)
    }

    /// Lazily evaluates the container size query (cold).
    #[inline]
    pub fn get_container_size_query(&self) -> ContainerSizeQueryResult {
        self.host.get_container_size_query()
    }

    /// Returns viewport size for viewport unit resolution (cold).
    #[inline]
    pub fn viewport_size_for_viewport_unit_resolution(
        &self,
        variant: ViewportVariant,
    ) -> Size2D<Au> {
        self.host
            .viewport_size_for_viewport_unit_resolution(variant)
    }

    /// Evaluates `sibling-count()` (cold).
    #[inline]
    pub fn query_sibling_count(&self) -> u32 {
        self.host.query_sibling_count()
    }

    /// Evaluates `sibling-index()` (cold).
    #[inline]
    pub fn query_sibling_index(&self) -> u32 {
        self.host.query_sibling_index()
    }

    /// Evaluates `random()` base value (cold).
    #[inline]
    pub fn random_base_value(&self, key: &RandomCacheKey) -> f32 {
        self.host.random_base_value(key)
    }
}

/// Concrete data-only snapshot passed to `ToAnimatedValue::to_animated_value`.
#[derive(Clone, Copy, Debug)]
pub struct AnimatedValueContext {
    /// The effective zoom of the style we're taking the value from.
    pub effective_zoom: Zoom,
    /// The computed font-size of the style (for `text-decoration-inset: auto`).
    pub font_size: CSSPixelLength,
}

/// Cold dynamic-dispatch interface for the 4 rare `ToResolvedValue` style-struct queries.
pub trait ResolvedContextHost {
    /// Returns the element's computed `color` (for resolving `currentColor`).
    fn current_color(&self) -> &AbsoluteColor;
    /// Returns the element's computed `font-size` (for numeric `line-height`).
    fn font_size(&self) -> CSSPixelLength;
    /// Returns whether the border style corresponding to `longhand` is `none` or `hidden`.
    fn border_style_is_none_or_hidden(&self, longhand: LonghandId) -> bool;
    /// Returns whether `animation-timeline` has its initial value (`auto`).
    fn has_initial_animation_timeline(&self) -> bool;
}

/// Concrete data-only snapshot + cold host passed to `ToResolvedValue::to_resolved_value`.
/// Constructing this touches ZERO style structs on `ComputedValues`.
#[derive(Clone, Copy)]
pub struct ResolvedValueContext<'a> {
    /// The effective zoom of the style being resolved.
    pub effective_zoom: Zoom,
    /// The overall property being resolved (borrowed, zero clone).
    pub for_property: &'a PropertyId,
    /// The current physical longhand being resolved.
    pub current_longhand: Option<LonghandId>,
    /// Whether the style is for `::before` or `::after`.
    pub is_before_or_after_pseudo: bool,
    /// Whether the style is for `::marker`.
    pub is_marker_pseudo: bool,
    /// Cold host for the 4 properties that read sibling style structs.
    pub host: &'a dyn ResolvedContextHost,
}

impl<'a> ResolvedValueContext<'a> {
    /// Returns the element's computed `color`.
    #[inline]
    pub fn current_color(&self) -> &AbsoluteColor {
        self.host.current_color()
    }

    /// Returns the element's computed `font-size`.
    #[inline]
    pub fn font_size(&self) -> CSSPixelLength {
        self.host.font_size()
    }

    /// Returns whether the border-style for `longhand` is `none` or `hidden`.
    #[inline]
    pub fn border_style_is_none_or_hidden(&self, longhand: LonghandId) -> bool {
        self.host.border_style_is_none_or_hidden(longhand)
    }

    /// Returns whether `animation-timeline` has its initial value (`auto`).
    #[inline]
    pub fn has_initial_animation_timeline(&self) -> bool {
        self.host.has_initial_animation_timeline()
    }
}
