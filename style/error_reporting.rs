//! Types used to report parsing errors (re-exported from `stylo_values_core`).

pub use stylo_values_core::error_reporting::{ContextualParseError, ParseErrorReporter};

/// A ParseErrorReporter that does nothing.
pub struct NullReporter;

impl ParseErrorReporter for NullReporter {
    fn report_error(
        &self,
        _url: &crate::stylesheets::UrlExtraData,
        _location: cssparser::SourceLocation,
        _error: ContextualParseError,
    ) {
    }
}
