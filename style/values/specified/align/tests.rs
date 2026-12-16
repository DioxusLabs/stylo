/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use super::*;
use crate::context::QuirksMode;
use crate::device::Device;
use crate::device::servo::{FontMetricsProvider, MediaData};
use crate::font_metrics::FontMetrics;
use crate::media_queries::MediaType;
use crate::properties::style_structs::Font;
use crate::properties::{
    ComputedValues, Importance, PropertyDeclaration, PropertyDeclarationBlock, PropertyId,
    SourcePropertyDeclaration, parse_one_declaration_into,
};
use crate::queries::values::{
    PrefersColorScheme, PrefersContrast, PrefersReducedMotion, PrefersReducedTransparency,
};
use crate::stylesheets::{CssRuleType, Origin, UrlExtraData};
use crate::values::computed::font::{GenericFontFamily, QueryFontMetricsFlags};
use crate::values::computed::{CSSPixelLength, Length};
use style_traits::ParsingMode;

#[derive(Debug)]
struct UnusedFontMetrics;

impl FontMetricsProvider for UnusedFontMetrics {
    fn query_font_metrics(
        &self,
        _: bool,
        _: &Font,
        _: CSSPixelLength,
        _: QueryFontMetricsFlags,
    ) -> FontMetrics {
        unreachable!()
    }

    fn base_size_for_generic(&self, _: GenericFontFamily) -> Length {
        unreachable!()
    }
}

fn device() -> Device {
    Device::new(
        ComputedValues::initial_values_with_font_override(Font::initial_values()),
        Box::new(UnusedFontMetrics),
        "".into(),
        (0, 0),
        MediaData {
            media_type: MediaType::screen(),
            viewport_size: euclid::Size2D::zero(),
            device_size: euclid::Size2D::zero(),
            device_pixel_ratio: euclid::Scale::new(1.),
            quirks_mode: QuirksMode::NoQuirks,
            prefers_color_scheme: PrefersColorScheme::Light,
            prefers_contrast: PrefersContrast::NoPreference,
            prefers_reduced_motion: PrefersReducedMotion::NoPreference,
            prefers_reduced_transparency: PrefersReducedTransparency::NoPreference,
            primary_pointer_capabilities: Default::default(),
            all_pointer_capabilities: Default::default(),
        },
    )
}

fn serialize(
    id: &PropertyId,
    declarations: impl IntoIterator<Item = PropertyDeclaration>,
) -> String {
    let mut block = PropertyDeclarationBlock::new();
    for declaration in declarations {
        block.push(declaration, Importance::Normal);
    }
    let mut css = String::new();
    block.property_value_to_css(id, &mut css).unwrap();
    css
}

fn compute(declaration: PropertyDeclaration, context: &Context) -> PropertyDeclaration {
    fn compute_value<T>(value: T, context: &Context) -> T
    where
        T: ToComputedValue + ToCss,
        T::ComputedValue: ToCss,
    {
        let computed = value.to_computed_value(context);
        let specified = T::from_computed_value(&computed);
        assert_eq!(computed.to_css_string(), specified.to_css_string());
        specified
    }

    macro_rules! resolve {
        ($($variant:ident),+) => {
            match declaration {
                $(PropertyDeclaration::$variant(value) =>
                    PropertyDeclaration::$variant(compute_value(value, context)),)+
                _ => unreachable!(),
            }
        };
    }
    resolve!(
        AlignContent,
        JustifyContent,
        AlignItems,
        JustifyItems,
        AlignSelf,
        JustifySelf
    )
}

#[test]
fn flow_relative_alignment() {
    assert!(!flow_alignment_enabled());
    let url_data = UrlExtraData::from(url::Url::parse("https://example.com/").unwrap());
    let device = device();
    Context::for_media_query_evaluation(&device, QuirksMode::NoQuirks, |context| {
        for enabled in [false, true] {
            static_prefs::set_pref!("layout.css.flow-relative-alignment.enabled", enabled);
            for property in [
                "align-content",
                "justify-content",
                "align-items",
                "justify-items",
                "align-self",
                "justify-self",
                "place-content",
                "place-items",
                "place-self",
            ] {
                let id = PropertyId::parse_unchecked_for_testing(property).unwrap();
                let parse = |value: &str| {
                    let mut declarations = SourcePropertyDeclaration::default();
                    parse_one_declaration_into(
                        &mut declarations,
                        id.clone(),
                        value,
                        Origin::Author,
                        &url_data,
                        None,
                        ParsingMode::DEFAULT,
                        QuirksMode::NoQuirks,
                        CssRuleType::Style,
                    )?;
                    Ok::<_, ()>(declarations.declarations)
                };

                for (specified, canonical) in [
                    ("safe flex-start", "safe flow-start"),
                    ("unsafe flex-end", "unsafe flow-end"),
                ] {
                    let declarations = parse(specified).unwrap();
                    assert_eq!(
                        serialize(&id, declarations.clone()),
                        specified,
                        "{property}"
                    );
                    let computed = declarations
                        .into_iter()
                        .map(|value| compute(value, context));
                    assert_eq!(
                        serialize(&id, computed),
                        if enabled { canonical } else { specified },
                        "{property}"
                    );

                    let alias = parse(canonical);
                    if enabled {
                        let alias = alias.unwrap();
                        assert_eq!(serialize(&id, alias.clone()), canonical, "{property}");
                        let computed = alias.into_iter().map(|value| compute(value, context));
                        assert_eq!(serialize(&id, computed), canonical, "{property}");
                    } else {
                        assert!(alias.is_err(), "{property}");
                    }
                }

                if enabled && property.starts_with("place-") {
                    let mixed = "flex-start flow-start";
                    let declarations = parse(mixed).unwrap();
                    assert_eq!(serialize(&id, declarations.clone()), mixed, "{property}");
                    let computed = declarations
                        .into_iter()
                        .map(|value| compute(value, context));
                    assert_eq!(serialize(&id, computed), "flow-start", "{property}");
                }

                for invalid in ["", "flow-start safe", "legacy flow-end"] {
                    assert!(parse(invalid).is_err(), "{property}: {invalid:?}");
                }
            }
        }

        let value = (AlignFlags::FLOW_START | AlignFlags::SAFE).to_computed_value(context);
        assert_eq!(value.value(), AlignFlags::FLEX_START);
        let flipped = SelfAlignment(value).flip_position();
        assert_eq!(flipped.value(), AlignFlags::FLEX_END);
        assert_eq!(flipped.to_css_string(), "safe flow-end");
    });
    static_prefs::set_pref!("layout.css.flow-relative-alignment.enabled", false);
}
