//! Computed CSS values re-exported from the split value crates, plus engine `Context`.

pub use stylo_values_core::values::computed::*;
pub use stylo_values_box::values::computed::box_;
pub use stylo_values_box::values::computed::transform;
pub use stylo_values_box::values::computed::box_::{
    AlignmentBaseline, Appearance, BackfaceVisibility, BaselineShift, BaselineSource, BoxAlign,
    BoxCollapse, BoxDirection, BoxOrient, BoxPack, BreakBetween, BreakWithin, Clear, Contain,
    ContainIntrinsicSize, ContainerName, ContainerType, ContentVisibility, DirectionProperty,
    Display, DominantBaseline, Float, ImageOrientation, Isolation, LineClamp, MarginTrim, Orient,
    Overflow, OverflowAnchor, OverflowClipMargin, OverscrollBehavior, Perspective,
    PositionProperty, Resize, ScrollBehavior, ScrollSnapAlign, ScrollSnapAxis, ScrollSnapStop,
    ScrollSnapStrictness, ScrollSnapType, ScrollbarGutter, ScrollbarInset, TextOrientation,
    TopLayer, TouchAction, Visibility, WillChange, WritingModeProperty, Zoom,
};
pub use stylo_values_box::values::computed::transform::{Rotate, Scale, Transform, TransformBox, TransformOperation};
pub use stylo_values_box::values::computed::transform::{TransformOrigin, TransformStyle, Translate};
pub use stylo_values_position::values::computed::align;
pub use stylo_values_position::values::computed::column;
pub use stylo_values_position::values::computed::counters;
pub use stylo_values_position::values::computed::flex;
pub use stylo_values_position::values::computed::page;
pub use stylo_values_position::values::computed::table;
pub use stylo_values_position::values::computed::align::{ContentDistribution, ItemPlacement, JustifyItems, SelfAlignment};
pub use stylo_values_position::values::computed::column::{ColumnCount, ColumnFill, ColumnSpan};
pub use stylo_values_position::values::computed::counters::{Content, ContentItem, CounterIncrement, CounterReset, CounterSet};
pub use stylo_values_position::values::computed::flex::FlexBasis;
pub use stylo_values_position::values::computed::page::{PageName, PageOrientation, PageSize, PageSizeOrientation, PaperSize};
pub use stylo_values_position::values::computed::table::{BorderCollapse, EmptyCells, TableLayout};
pub use stylo_values_position::values::generics::grid::GridTemplateComponent as GenericGridTemplateComponent;
pub use stylo_values_position::values::computed::TrackBreadth;
pub use stylo_values_position::values::computed::TrackSize;
pub use stylo_values_position::values::computed::ImplicitGridTracks;
pub use stylo_values_position::values::computed::TrackList;
pub use stylo_values_position::values::computed::GridLine;
pub use stylo_values_position::values::computed::GridTemplateComponent;
pub use stylo_values_graphics::values::computed::background;
pub use stylo_values_graphics::values::computed::basic_shape;
pub use stylo_values_graphics::values::computed::border;
pub use stylo_values_graphics::values::computed::corner_shape;
pub use stylo_values_graphics::values::computed::effects;
pub use stylo_values_graphics::values::computed::motion;
pub use stylo_values_graphics::values::computed::outline;
pub use stylo_values_graphics::values::computed::svg;
pub use stylo_values_graphics::values::computed::background::{
    BackgroundClip, BackgroundOrigin, BackgroundRepeat, BackgroundSize, ImageLayerAttachment,
};
pub use stylo_values_graphics::values::computed::basic_shape::FillRule;
pub use stylo_values_graphics::values::computed::border::{
    BorderCornerRadius, BorderImageRepeat, BorderImageSideWidth, BorderImageSlice,
    BorderImageWidth, BorderRadius, BorderSideOffset, BorderSideWidth, BorderSpacing,
    BoxDecorationBreak, FloatEdge, LineWidth,
};
pub use stylo_values_graphics::values::computed::corner_shape::{CornerShape, CornerShapeRect};
pub use stylo_values_graphics::values::computed::effects::{Blend, BoxShadow, Filter, SimpleShadow};
pub use stylo_values_graphics::values::computed::motion::{OffsetPath, OffsetPosition, OffsetRotate};
pub use stylo_values_graphics::values::computed::outline::OutlineStyle;
pub use stylo_values_graphics::values::computed::svg::{
    ColorInterpolation, DProperty, MaskComposite, MaskMode, MaskType, MozContextProperties,
    ShapeRendering, StrokeLinecap, StrokeLinejoin, TextAnchor,
};
pub use stylo_values_graphics::values::computed::svg::{SVGLength, SVGOpacity, SVGPaint, SVGPaintKind};
pub use stylo_values_graphics::values::computed::svg::{SVGPaintOrder, SVGStrokeDashArray, SVGWidth, VectorEffect};
pub use stylo_values_text_ui::values::computed::animation;
pub use stylo_values_text_ui::values::computed::easing;
pub use stylo_values_text_ui::values::computed::list;
pub use stylo_values_text_ui::values::computed::text;
pub use stylo_values_text_ui::values::computed::ui;
pub use stylo_values_text_ui::values::computed::animation::{
    AnimationComposition, AnimationDirection, AnimationDuration, AnimationFillMode,
    AnimationIterationCount, AnimationName, AnimationPlayState, AnimationRangeEnd,
    AnimationRangeStart, AnimationTimeline, ScrollAxis, TimelineName, TransitionBehavior,
    TransitionProperty, ViewTimelineInset, ViewTransitionClass, ViewTransitionName,
};
pub use stylo_values_text_ui::values::computed::easing::TimingFunction;
pub use stylo_values_text_ui::values::computed::list::{ListStylePosition, ListStyleType, Quotes};
pub use stylo_values_text_ui::values::computed::text::{
    HyphenateCharacter, HyphenateLimitChars, Hyphens, RubyAlign, TextCombineUpright,
    TextDecorationStyle, TextRendering, TextSecurity, TextSizeAdjust, TextWrapMode, TextWrapStyle,
    UnicodeBidi, WhiteSpaceCollapse,
};
pub use stylo_values_text_ui::values::computed::text::{InitialLetter, LetterSpacing, LineBreak, TextIndent};
pub use stylo_values_text_ui::values::computed::text::{OverflowWrap, RubyPosition, TextOverflow, WordBreak, WordSpacing};
pub use stylo_values_text_ui::values::computed::text::{TextAlign, TextAlignLast, TextEmphasisPosition, TextEmphasisStyle};
pub use stylo_values_text_ui::values::computed::text::{TextAutospace, TextUnderlinePosition};
pub use stylo_values_text_ui::values::computed::text::{TextBoxEdge, TextBoxTrim};
pub use stylo_values_text_ui::values::computed::text::{
    TextDecorationInset, TextDecorationLength, TextDecorationSkipInk, TextJustify,
};
pub use stylo_values_text_ui::values::computed::ui::CursorImage;
pub use stylo_values_text_ui::values::computed::ui::{
    BoolInteger, Cursor, FieldSizing, ImeMode, Inert, Interactivity, MozTheme, PointerEvents,
    ScrollbarColor, ScrollbarWidth, UserFocus, UserSelect, WindowDragging, WindowShadow,
};

pub use crate::values::specified::{BorderStyle, TextDecorationLine, TextTransform};
pub mod param;
pub use self::param::LinkParameters;

use crate::computed_value_flags::ComputedValueFlags;
use crate::context::{QuirksMode, TreeCountingCaches};
use crate::custom_properties::ComputedCustomProperties;
use crate::device::Device;
use crate::dom::{DummyElementContext, ElementContext};
use crate::font_metrics::{FontMetrics, FontMetricsOrientation, QueryFontMetricsFlags};
use crate::logical_geometry::WritingMode;
use crate::properties::{self, ComputedValues, StyleBuilder};
use crate::rule_cache::RuleCacheConditions;
use crate::rule_tree::{CascadeLevel, RuleCascadeFlags};
use crate::stylesheets::container_rule::{ContainerInfo, ContainerSizeQuery, ContainerSizeQueryResult};
use servo_arc::Arc;
use crate::stylist::Stylist;
use crate::values::context::{
    ComputeContextHost, ComputeSnapshot, FontSizeMetrics, RootFontMetricUnit,
};
use crate::values::specified::color::{ColorSchemeFlags, SystemColor};
use crate::values::specified::length::{FontBaseSize, LineHeightBase};
use crate::values::specified::random::RandomCacheKey;
use euclid::{Size2D, default};
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use std::cell::RefCell;
use std::hash::{Hash, Hasher};
use style_traits::dom::OpaqueNode;

/// Information needed to evaluate an individual property.
pub struct Context<'a> {
    /// Values accessed through this need to be in the properties "computed
    /// early": color, text-decoration, font-size, display, position, float,
    /// border-*-style, outline-style, font-family, writing-mode...
    pub builder: StyleBuilder<'a>,

    /// A cached computed system font value, for use by gecko.
    ///
    /// See properties/longhands/font.mako.rs
    #[cfg(feature = "gecko")]
    pub cached_system_font: Option<properties::gecko::system_font::ComputedSystemFont>,

    /// A dummy option for servo so initializing a computed::Context isn't
    /// painful.
    ///
    /// TODO(emilio): Make constructors for Context, and drop this.
    #[cfg(feature = "servo")]
    pub cached_system_font: Option<()>,

    /// Whether or not we are computing the media list in a media query.
    pub in_media_query: bool,

    /// Whether or not we are computing the container query condition.
    pub in_container_query: bool,

    /// The quirks mode of this context.
    pub quirks_mode: QuirksMode,

    /// Whether this computation is being done for a SMIL animation.
    ///
    /// This is used to allow certain properties to generate out-of-range
    /// values, which SMIL allows.
    pub for_smil_animation: bool,

    /// Returns the container information to evaluate a given container query.
    pub container_info: Option<ContainerInfo>,

    /// Whether we're computing a value for a non-inherited property.
    /// False if we are computed a value for an inherited property or not computing for a property
    /// at all (e.g. in a media query evaluation).
    pub for_non_inherited_property: bool,

    /// The conditions to cache a rule node on the rule cache.
    ///
    /// FIXME(emilio): Drop the refcell.
    pub rule_cache_conditions: RefCell<&'a mut RuleCacheConditions>,

    /// The cascade level in the shadow tree hierarchy.
    pub scope: CascadeLevel,

    /// The set of RuleCascadeFlags whose rules should be included during the
    /// cascade. STARTING_STYLE is set from the caller for re-cascade.
    /// APPEARANCE_BASE is added dynamically after the appearance property is
    /// resolved to a non-None value.
    pub included_cascade_flags: RuleCascadeFlags,

    /// Container size query for this context.
    container_size_query: RefCell<ContainerSizeQuery<'a>>,

    /// Element context for the element being styled, used to resolve tree-counting functions
    /// (`sibling-index()`, `sibling-count()`) and attribute values (`attr()`).
    element_context: &'a dyn ElementContext,

    /// Caches for evaluation of tree-counting functions.
    pub tree_counting_caches: RefCell<&'a mut TreeCountingCaches>,

    /// Concrete data-only snapshot of hot cascade/device state, synced whenever
    /// prioritary properties change.
    pub snapshot: ComputeSnapshot,
}

impl<'a> Context<'a> {
    #[inline]
    fn build_snapshot(builder: &StyleBuilder<'_>) -> ComputeSnapshot {
        use crate::properties::longhands::writing_mode::computed_value::T as SpecifiedWritingMode;
        let font = builder.get_font();
        let parent_font = builder.get_parent_font();
        let cur_fs = font.slow_clone_font_size();
        let par_fs = parent_font.slow_clone_font_size();
        let device = builder.device;
        ComputeSnapshot {
            effective_zoom: builder.effective_zoom,
            effective_zoom_for_inheritance: builder.effective_zoom_for_inheritance,
            writing_mode: builder.writing_mode,
            color_scheme: builder.color_scheme,
            is_root_element: builder.is_root_element,
            text_zoom_enabled: font.get__x_text_scale().text_zoom_enabled(),
            chrome_rules_enabled: device.chrome_rules_enabled_for_document(),
            is_dark_color_scheme: device.is_dark_color_scheme(builder.color_scheme),
            writing_mode_is_horizontal_tb: *builder.get_inherited_box().get_writing_mode()
                == SpecifiedWritingMode::HorizontalTb,
            inherited_writing_mode_is_bidi_ltr: builder.inherited_writing_mode().is_bidi_ltr(),
            current_font_size: FontSizeMetrics {
                computed_size: cur_fs.computed_size,
                used_size: cur_fs.used_size,
            },
            parent_font_size: FontSizeMetrics {
                computed_size: par_fs.computed_size,
                used_size: par_fs.used_size,
            },
            root_font_size: device.root_font_size(),
            device_pixel_ratio: device.device_pixel_ratio().get(),
            app_units_per_device_pixel: device.app_units_per_device_pixel(),
            parent_color: *builder.get_parent_inherited_text().get_color(),
        }
    }

    /// Refreshes the hot concrete snapshot from `self.builder`.
    /// Called after prioritary properties (`writing-mode`, `zoom`, `font-size`,
    /// `color-scheme`, etc.) mutate `self.builder`.
    #[inline]
    pub fn sync_snapshot(&mut self) {
        self.snapshot = Self::build_snapshot(&self.builder);
    }

    /// Produces a lightweight borrowed `ValueContext` for `ToComputedValue`.
    #[inline]
    pub fn as_value_context(&self) -> ValueContext<'_, 'a> {
        debug_assert_eq!(self.snapshot.effective_zoom, self.builder.effective_zoom);
        debug_assert_eq!(self.snapshot.writing_mode, self.builder.writing_mode);
        debug_assert_eq!(self.snapshot.color_scheme, self.builder.color_scheme);
        debug_assert_eq!(
            self.snapshot.current_font_size.computed_size,
            self.builder.get_font().slow_clone_font_size().computed_size
        );
        ValueContext {
            snapshot: &self.snapshot,
            quirks_mode: self.quirks_mode,
            scope: self.scope,
            in_media_query: self.in_media_query,
            in_container_query: self.in_container_query,
            for_non_inherited_property: self.for_non_inherited_property,
            for_smil_animation: self.for_smil_animation,
            rule_cache_conditions: &self.rule_cache_conditions,
            flags: &self.builder.flags,
            host: self,
        }
    }
    /// Lazily evaluate the container size query, returning the result.
    pub fn get_container_size_query(&self) -> ContainerSizeQueryResult {
        let mut resolved = self.container_size_query.borrow_mut();
        resolved.get()
    }

    /// Creates a suitable context for media query evaluation, in which
    /// font-relative units compute against the system_font, and executes `f`
    /// with it.
    pub fn for_media_query_evaluation<F, R>(device: &Device, quirks_mode: QuirksMode, f: F) -> R
    where
        F: FnOnce(&Context) -> R,
    {
        let mut conditions = RuleCacheConditions::default();
        let mut tree_counting_caches = TreeCountingCaches::default();
        let builder = StyleBuilder::for_inheritance(device, None, None, None);
        let snapshot = Self::build_snapshot(&builder);
        let context = Context {
            builder,
            cached_system_font: None,
            in_media_query: true,
            in_container_query: false,
            quirks_mode,
            for_smil_animation: false,
            container_info: None,
            for_non_inherited_property: false,
            rule_cache_conditions: RefCell::new(&mut conditions),
            scope: CascadeLevel::same_tree_author_normal(),
            included_cascade_flags: RuleCascadeFlags::empty(),
            container_size_query: RefCell::new(ContainerSizeQuery::none()),
            element_context: &DummyElementContext {},
            tree_counting_caches: RefCell::new(&mut tree_counting_caches),
            snapshot,
        };
        f(&context)
    }

    /// Creates a suitable context for container query evaluation for the style
    /// specified.
    pub fn for_container_query_evaluation<F, R>(
        device: &Device,
        stylist: Option<&Stylist>,
        container_info_and_style: Option<(ContainerInfo, Arc<ComputedValues>)>,
        container_size_query: ContainerSizeQuery,
        element_context: &dyn ElementContext,
        f: F,
    ) -> R
    where
        F: FnOnce(&Context) -> R,
    {
        let mut conditions = RuleCacheConditions::default();
        let mut tree_counting_caches = TreeCountingCaches::default();

        let (container_info, style) = match container_info_and_style {
            Some((ci, s)) => (Some(ci), Some(s)),
            None => (None, None),
        };

        let style = style.as_deref();
        let quirks_mode = device.quirks_mode();
        let builder = StyleBuilder::for_inheritance(device, stylist, style, None);
        let snapshot = Self::build_snapshot(&builder);
        let context = Context {
            builder,
            cached_system_font: None,
            in_media_query: false,
            in_container_query: true,
            quirks_mode,
            for_smil_animation: false,
            container_info,
            for_non_inherited_property: false,
            rule_cache_conditions: RefCell::new(&mut conditions),
            scope: CascadeLevel::same_tree_author_normal(),
            included_cascade_flags: RuleCascadeFlags::empty(),
            container_size_query: RefCell::new(container_size_query),
            element_context,
            tree_counting_caches: RefCell::new(&mut tree_counting_caches),
            snapshot,
        };

        f(&context)
    }

    /// Creates a context suitable for more general cases.
    pub fn new(
        builder: StyleBuilder<'a>,
        quirks_mode: QuirksMode,
        rule_cache_conditions: &'a mut RuleCacheConditions,
        container_size_query: ContainerSizeQuery<'a>,
        mut included_cascade_flags: RuleCascadeFlags,
        element_context: &'a dyn ElementContext,
        tree_counting_caches: &'a mut TreeCountingCaches,
    ) -> Self {
        if builder
            .flags()
            .intersects(ComputedValueFlags::IS_IN_APPEARANCE_BASE_SUBTREE)
        {
            included_cascade_flags.insert(RuleCascadeFlags::APPEARANCE_BASE);
        }
        let snapshot = Self::build_snapshot(&builder);
        Self {
            builder,
            cached_system_font: None,
            in_media_query: false,
            in_container_query: false,
            quirks_mode,
            container_info: None,
            for_smil_animation: false,
            for_non_inherited_property: false,
            rule_cache_conditions: RefCell::new(rule_cache_conditions),
            scope: CascadeLevel::same_tree_author_normal(),
            included_cascade_flags,
            container_size_query: RefCell::new(container_size_query),
            element_context,
            tree_counting_caches: RefCell::new(tree_counting_caches),
            snapshot,
        }
    }

    /// Creates a context suitable for computing animations.
    pub fn new_for_animation(
        builder: StyleBuilder<'a>,
        for_smil_animation: bool,
        quirks_mode: QuirksMode,
        rule_cache_conditions: &'a mut RuleCacheConditions,
        container_size_query: ContainerSizeQuery<'a>,
        element_context: &'a dyn ElementContext,
        tree_counting_caches: &'a mut TreeCountingCaches,
    ) -> Self {
        let snapshot = Self::build_snapshot(&builder);
        Self {
            builder,
            cached_system_font: None,
            in_media_query: false,
            in_container_query: false,
            quirks_mode,
            container_info: None,
            for_smil_animation,
            for_non_inherited_property: false,
            rule_cache_conditions: RefCell::new(rule_cache_conditions),
            scope: CascadeLevel::same_tree_author_normal(),
            included_cascade_flags: RuleCascadeFlags::empty(),
            container_size_query: RefCell::new(container_size_query),
            element_context,
            tree_counting_caches: RefCell::new(tree_counting_caches),
            snapshot,
        }
    }

    /// Creates a context suitable for computing the initial value of @property.
    pub fn new_for_initial_at_property_value(
        stylist: &'a Stylist,
        rule_cache_conditions: &'a mut RuleCacheConditions,
        tree_counting_caches: &'a mut TreeCountingCaches,
    ) -> Self {
        let builder = StyleBuilder::new(stylist.device(), Some(stylist), None, None, None, false);
        let snapshot = Self::build_snapshot(&builder);
        Self {
            builder,
            cached_system_font: None,
            // Because font-relative values are disallowed in @property initial values, we do not
            // need to keep track of whether we're in a media query, whether we're in a container
            // query, and so on.
            in_media_query: false,
            in_container_query: false,
            quirks_mode: stylist.quirks_mode(),
            container_info: None,
            for_smil_animation: false,
            for_non_inherited_property: false,
            rule_cache_conditions: RefCell::new(rule_cache_conditions),
            scope: CascadeLevel::same_tree_author_normal(),
            included_cascade_flags: RuleCascadeFlags::empty(),
            container_size_query: RefCell::new(ContainerSizeQuery::none()),
            element_context: &DummyElementContext {},
            tree_counting_caches: RefCell::new(tree_counting_caches),
            snapshot,
        }
    }

    /// The current device.
    pub fn device(&self) -> &Device {
        self.builder.device
    }

    /// Get the inherited custom properties map.
    pub fn inherited_custom_properties(&self) -> &ComputedCustomProperties {
        self.builder.inherited_custom_properties()
    }

    /// Whether the style is for the root element.
    pub fn is_root_element(&self) -> bool {
        self.builder.is_root_element
    }

    /// Queries font metrics.
    pub fn query_font_metrics(
        &self,
        base_size: FontBaseSize,
        orientation: FontMetricsOrientation,
        mut flags: QueryFontMetricsFlags,
    ) -> FontMetrics {
        if self.for_non_inherited_property {
            self.rule_cache_conditions.borrow_mut().set_uncacheable();
        }
        self.builder.add_flags(match base_size {
            FontBaseSize::CurrentStyle => ComputedValueFlags::DEPENDS_ON_SELF_FONT_METRICS,
            FontBaseSize::InheritedStyle => ComputedValueFlags::DEPENDS_ON_INHERITED_FONT_METRICS,
        });
        let size = base_size.resolve(&self.as_value_context()).used_size();
        let style = self.style();

        let (wm, font) = match base_size {
            FontBaseSize::CurrentStyle => (style.writing_mode, style.get_font()),
            // This is only used for font-size computation.
            FontBaseSize::InheritedStyle => {
                (*style.inherited_writing_mode(), style.get_parent_font())
            },
        };

        let vertical = match orientation {
            FontMetricsOrientation::MatchContextPreferHorizontal => {
                wm.is_vertical() && wm.is_upright()
            },
            FontMetricsOrientation::MatchContextPreferVertical => wm.is_text_vertical(),
            FontMetricsOrientation::Horizontal => false,
        };
        if !self.in_media_query {
            flags |= QueryFontMetricsFlags::USE_USER_FONT_SET
        }
        self.device()
            .query_font_metrics(vertical, font, size, flags, /* track_changes = */ true)
    }

    /// The current viewport size, used to resolve viewport units.
    pub fn viewport_size_for_viewport_unit_resolution(
        &self,
        variant: ViewportVariant,
    ) -> default::Size2D<Au> {
        self.builder
            .add_flags(ComputedValueFlags::USES_VIEWPORT_UNITS);
        self.builder
            .device
            .au_viewport_size_for_viewport_unit_resolution(variant)
    }

    fn resolve_tree_counting_result(&self) -> TreeCountingResult {
        // https://drafts.csswg.org/css-values-5/#tree-counting
        // > A tree-counting function is a type of loosely-matched tree-scoped reference.
        //
        // As a loosely-matched reference, the tree-counting function can only match if
        // the declaration is in the same or descendant shadow tree of the element. It
        // does not match if the declaration is in a containing tree, so it must return
        // the default sibling index and count of 1.
        if self
            .current_scope()
            .shadow_order()
            .is_in_same_or_containing_tree()
        {
            return TreeCountingResult::default();
        }

        self.tree_counting_caches
            .borrow_mut()
            .get_or_compute(self.element_context)
    }

    /// Returns the number of siblings of the element that matches the declaration
    /// (including the element itself). Also marks the style as depending on sibling-count().
    pub fn query_sibling_count(&self) -> u32 {
        self.builder
            .add_flags(ComputedValueFlags::USES_SIBLING_COUNT);
        if let Some(p) = self.element_context.opaque_parent() {
            self.rule_cache_conditions
                .borrow_mut()
                .set_sibling_count_parent_dependency(p);
        } else {
            // Don't bother - not common enough to try to make this cacheable.
            self.rule_cache_conditions.borrow_mut().set_uncacheable();
        }
        self.resolve_tree_counting_result().sibling_count
    }

    /// Returns the 1-based index of the element that matches the declaration amongst its
    /// siblings. Also marks the style as depending on sibling-index().
    pub fn query_sibling_index(&self) -> u32 {
        self.builder
            .add_flags(ComputedValueFlags::USES_SIBLING_INDEX);
        self.rule_cache_conditions.borrow_mut().set_uncacheable();
        self.resolve_tree_counting_result().sibling_index
    }

    /// Returns the random base value for the given random cache key. This constructs a
    /// PRNG seed by hashing the components of the key's specified random cache name,
    /// and then generating a random value from the seed. This ensures that the same
    /// random cache name always results in the same random base value.
    /// https://drafts.csswg.org/css-values-5/#random-caching
    pub fn random_base_value(&self, key: &RandomCacheKey) -> f32 {
        let mut hasher = self.device().document_random_hasher();
        key.name.hash(&mut hasher);
        key.ua_ident.hash(&mut hasher);
        if key.is_element_scoped {
            debug_assert!(
                self.element_context.random_seed().is_some(),
                "Element-scoped random without element context"
            );
            self.builder
                .add_flags(ComputedValueFlags::USES_ELEMENT_SCOPED_RANDOM);
            self.rule_cache_conditions.borrow_mut().set_uncacheable();
            self.element_context.random_seed().hash(&mut hasher);
        }

        // Returns a float in the range [0, 1).
        SmallRng::seed_from_u64(hasher.finish()).r#gen()
    }

    /// Whether we're in a media or container query.
    pub fn in_media_or_container_query(&self) -> bool {
        self.in_media_query || self.in_container_query
    }

    /// The default computed style we're getting our reset style from.
    pub fn default_style(&self) -> &ComputedValues {
        self.builder.default_style()
    }

    /// The current style.
    pub fn style(&self) -> &StyleBuilder<'a> {
        &self.builder
    }

    /// The current tree scope.
    pub fn current_scope(&self) -> CascadeLevel {
        self.scope
    }

    /// Apply text-zoom if enabled.
    pub fn maybe_zoom_text(&self, size: CSSPixelLength) -> CSSPixelLength {
        if self
            .style()
            .get_font()
            .get__x_text_scale()
            .text_zoom_enabled()
        {
            self.device().zoom_text(size)
        } else {
            size
        }
    }

    /// Get the parent node of the element we're styling, if exists.
    pub fn parent_node(&self) -> Option<OpaqueNode> {
        self.element_context.opaque_parent()
    }
}

impl ComputeContextHost for Context<'_> {
    fn query_font_metrics(
        &self,
        base_size: FontBaseSize,
        orientation: FontMetricsOrientation,
        flags: QueryFontMetricsFlags,
    ) -> FontMetrics {
        Context::query_font_metrics(self, base_size, orientation, flags)
    }

    fn get_container_size_query(&self) -> ContainerSizeQueryResult {
        Context::get_container_size_query(self)
    }

    fn viewport_size_for_viewport_unit_resolution(
        &self,
        variant: ViewportVariant,
    ) -> default::Size2D<app_units::Au> {
        Context::viewport_size_for_viewport_unit_resolution(self, variant)
    }

    fn calc_line_height(
        &self,
        line_height_base: LineHeightBase,
        use_default_style: bool,
    ) -> NonNegativeLength {
        if use_default_style {
            self.device()
                .calc_line_height(self.default_style().get_font(), self.style().writing_mode, None)
        } else {
            self.builder
                .calc_line_height(self.device(), line_height_base, self.style().writing_mode)
        }
    }

    fn root_font_metric(&self, unit: RootFontMetricUnit) -> CSSPixelLength {
        match unit {
            RootFontMetricUnit::Ex => self.device().root_font_metrics_ex(),
            RootFontMetricUnit::Ch => self.device().root_font_metrics_ch(),
            RootFontMetricUnit::Cap => self.device().root_font_metrics_cap(),
            RootFontMetricUnit::Ic => self.device().root_font_metrics_ic(),
            RootFontMetricUnit::Lh => self.device().root_line_height(),
        }
    }

    fn system_color(
        &self,
        color: SystemColor,
        scheme: ColorSchemeFlags,
    ) -> crate::color::AbsoluteColor {
        self.device().system_color(color, scheme)
    }

    fn body_text_color(&self) -> crate::color::AbsoluteColor {
        self.device().body_text_color()
    }

    fn zoom_text(&self, size: CSSPixelLength) -> CSSPixelLength {
        self.device().zoom_text(size)
    }

    fn is_supported_mime_type(&self, mime_type: &str) -> bool {
        self.device().is_supported_mime_type(mime_type)
    }

    fn font_keyword_base_size(&self) -> CSSPixelLength {
        let font = self.style().get_font();
        #[cfg(feature = "servo")]
        let family = &font.font_family.families;
        #[cfg(feature = "gecko")]
        let family = &font.mFont.family.families;
        let generic = family
            .single_generic()
            .unwrap_or(self::font::GenericFontFamily::None);
        #[cfg(feature = "gecko")]
        {
            self.device()
                .base_size_for_generic(&font.mLanguage.0, generic)
        }
        #[cfg(feature = "servo")]
        {
            self.device().base_size_for_generic(generic)
        }
    }

    fn parent_font_weight_float(&self) -> f32 {
        self.builder.get_parent_font().get_font_weight().value()
    }

    fn parent_font_keyword_info_raw(&self) -> (u8, f32, CSSPixelLength) {
        let kw = self
            .builder
            .get_parent_font()
            .slow_clone_font_size()
            .keyword_info;
        (kw.kw as u8, kw.factor, kw.offset)
    }

    fn parent_math_info(&self) -> (i8, bool) {
        use crate::properties::longhands::math_style::SpecifiedValue as MathStyleValue;
        let parent_font = self.builder.get_parent_font();
        (
            *parent_font.get_math_depth(),
            *parent_font.get_math_style() == MathStyleValue::Compact,
        )
    }

    fn parent_text_align_u8(&self) -> u8 {
        *self.builder.get_parent_inherited_text().get_text_align() as u8
    }

    fn query_sibling_count(&self) -> u32 {
        Context::query_sibling_count(self)
    }

    fn query_sibling_index(&self) -> u32 {
        Context::query_sibling_index(self)
    }

    fn random_base_value(&self, key: &RandomCacheKey) -> f32 {
        Context::random_base_value(self, key)
    }
}

