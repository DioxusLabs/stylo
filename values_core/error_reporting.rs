/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Core types used to report parsing errors.

use crate::stylesheets::UrlExtraData;
use cssparser::{BasicParseErrorKind, ParseErrorKind, SourceLocation};
use std::fmt;
use style_traits::ParseError;

/// Errors that can be encountered while parsing CSS.
#[derive(Debug)]
pub enum ContextualParseError<'a> {
    /// A property declaration was not recognized.
    UnsupportedPropertyDeclaration(&'a str, ParseError),
    /// A property descriptor was not recognized.
    UnsupportedPropertyDescriptor(&'a str, ParseError),
    /// A font face descriptor was not recognized.
    UnsupportedFontFaceDescriptor(&'a str, ParseError),
    /// A font feature values descriptor was not recognized.
    UnsupportedFontFeatureValuesDescriptor(&'a str, ParseError),
    /// A font palette values descriptor was not recognized.
    UnsupportedFontPaletteValuesDescriptor(&'a str, ParseError),
    /// A keyframe rule was not valid.
    InvalidKeyframeRule(&'a str, ParseError),
    /// A font feature values rule was not valid.
    InvalidFontFeatureValuesRule(&'a str, ParseError),
    /// A rule was invalid for some reason.
    InvalidRule(&'a str, ParseError),
    /// A rule was not recognized.
    UnsupportedRule(&'a str, ParseError),
    /// A viewport descriptor declaration was not recognized.
    UnsupportedViewportDescriptorDeclaration(&'a str, ParseError),
    /// A counter style descriptor declaration was not recognized.
    UnsupportedCounterStyleDescriptorDeclaration(&'a str, ParseError),
    /// A counter style rule had no symbols.
    InvalidCounterStyleWithoutSymbols(String),
    /// A counter style rule had less than two symbols.
    InvalidCounterStyleNotEnoughSymbols(String),
    /// A counter style rule did not have additive-symbols.
    InvalidCounterStyleWithoutAdditiveSymbols,
    /// A counter style rule had extends with symbols.
    InvalidCounterStyleExtendsWithSymbols,
    /// A counter style rule had extends with additive-symbols.
    InvalidCounterStyleExtendsWithAdditiveSymbols,
    /// A media rule was invalid for some reason.
    InvalidMediaRule(&'a str, ParseError),
    /// A value was not recognized.
    UnsupportedValue(&'a str, ParseError),
    /// A never-matching `:host` selector was found.
    NeverMatchingHostSelector(String),
    /// A view-transition declaration was not recognized.
    UnsupportedViewTransitionDescriptor(&'a str, ParseError),
}

impl<'a> fmt::Display for ContextualParseError<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fn parse_error_to_str(err: &ParseError, f: &mut fmt::Formatter) -> fmt::Result {
            match err.kind {
                ParseErrorKind::Basic(BasicParseErrorKind::UnexpectedToken) => {
                    write!(f, "found unexpected token")
                },
                ParseErrorKind::Basic(BasicParseErrorKind::TooManyNestedBlocks) => {
                    write!(f, "too many nested blocks")
                },
                ParseErrorKind::Basic(BasicParseErrorKind::EndOfInput) => {
                    write!(f, "unexpected end of input")
                },
                ParseErrorKind::Basic(BasicParseErrorKind::AtRuleInvalid) => {
                    write!(f, "@ rule invalid")
                },
                ParseErrorKind::Basic(BasicParseErrorKind::AtRuleBodyInvalid) => {
                    write!(f, "@ rule invalid")
                },
                ParseErrorKind::Basic(BasicParseErrorKind::QualifiedRuleInvalid) => {
                    write!(f, "qualified rule invalid")
                },
                ParseErrorKind::Custom(ref err) => write!(f, "{:?}", err),
            }
        }

        match *self {
            ContextualParseError::UnsupportedPropertyDeclaration(decl, ref err) => {
                write!(f, "Unsupported property declaration: '{}', ", decl)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::UnsupportedPropertyDescriptor(decl, ref err) => {
                write!(f, "Unsupported @property descriptor declaration: '{}', ", decl)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::UnsupportedFontFaceDescriptor(decl, ref err) => {
                write!(f, "Unsupported @font-face descriptor declaration: '{}', ", decl)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::UnsupportedFontFeatureValuesDescriptor(decl, ref err) => {
                write!(f, "Unsupported @font-feature-values descriptor declaration: '{}', ", decl)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::UnsupportedFontPaletteValuesDescriptor(decl, ref err) => {
                write!(f, "Unsupported @font-palette-values descriptor declaration: '{}', ", decl)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::InvalidKeyframeRule(rule, ref err) => {
                write!(f, "Invalid keyframe rule: '{}', ", rule)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::InvalidFontFeatureValuesRule(rule, ref err) => {
                write!(f, "Invalid font feature value rule: '{}', ", rule)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::InvalidRule(rule, ref err) => {
                write!(f, "Invalid rule: '{}', ", rule)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::UnsupportedRule(rule, ref err) => {
                write!(f, "Unsupported rule: '{}', ", rule)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::UnsupportedViewportDescriptorDeclaration(decl, ref err) => {
                write!(f, "Unsupported @viewport descriptor declaration: '{}', ", decl)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::UnsupportedCounterStyleDescriptorDeclaration(decl, ref err) => {
                write!(f, "Unsupported @counter-style descriptor declaration: '{}', ", decl)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::InvalidCounterStyleWithoutSymbols(ref system) => {
                write!(f, "Invalid @counter-style rule: 'system: {}' without 'symbols'", system)
            },
            ContextualParseError::InvalidCounterStyleNotEnoughSymbols(ref system) => {
                write!(f, "Invalid @counter-style rule: 'system: {}' less than two 'symbols'", system)
            },
            ContextualParseError::InvalidCounterStyleWithoutAdditiveSymbols => {
                write!(f, "Invalid @counter-style rule: 'system: additive' without 'additive-symbols'")
            },
            ContextualParseError::InvalidCounterStyleExtendsWithSymbols => {
                write!(f, "Invalid @counter-style rule: 'system: extends …' with 'symbols'")
            },
            ContextualParseError::InvalidCounterStyleExtendsWithAdditiveSymbols => {
                write!(f, "Invalid @counter-style rule: 'system: extends …' with 'additive-symbols'")
            },
            ContextualParseError::InvalidMediaRule(media_rule, ref err) => {
                write!(f, "Invalid media rule: {}, ", media_rule)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::UnsupportedValue(value, ref err) => {
                write!(f, "Unsupported value: '{}', ", value)?;
                parse_error_to_str(err, f)
            },
            ContextualParseError::NeverMatchingHostSelector(ref selector) => {
                write!(f, "Never-matching :host selector: {}", selector)
            },
            ContextualParseError::UnsupportedViewTransitionDescriptor(decl, ref err) => {
                write!(f, "Unsupported @view-transition descriptor declaration: '{}', ", decl)?;
                parse_error_to_str(err, f)
            },
        }
    }
}

/// A generic trait for an error reporter.
pub trait ParseErrorReporter: Sync {
    /// Called when the style engine detects an error.
    fn report_error(
        &self,
        url: &UrlExtraData,
        location: SourceLocation,
        error: ContextualParseError,
    );
}

/// An error reporter that reports the errors to the `log` crate at `info` level.
pub struct RustLogReporter;

impl ParseErrorReporter for RustLogReporter {
    fn report_error(
        &self,
        url: &UrlExtraData,
        location: SourceLocation,
        error: ContextualParseError,
    ) {
        if log_enabled!(log::Level::Info) {
            info!(
                "Url:\t{}\n{}:{} {}",
                url.as_str(),
                location.line,
                location.column,
                error
            )
        }
    }
}
