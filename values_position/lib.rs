#[allow(clippy::single_component_path_imports)]
pub use cssparser;

#[macro_use]
extern crate bitflags;
#[macro_use]
extern crate log;
#[macro_use]
extern crate serde;
#[cfg(feature = "servo")]
#[macro_use]
extern crate stylo_atoms;
#[macro_use]
extern crate static_assertions;

pub use stylo_values_core::{
    bezier, color, computed_value_flags, context, counter_style, derives, error_reporting,
    font_metrics, logical_geometry, macros, parser, piecewise_linear, prefs, properties,
    rule_tree, selector_map, shared_lock, str, stylesheets, substitution, typed_om, url, use_counters,
    AllocErr, ArcSlice, Atom, CaseSensitivityExt, FxHashMap, FxHashSet, LocalName, Namespace,
    One, OwnedArray, OwnedSlice, OwnedStr, Prefix, Zero, ZeroNoPercent,
};
#[macro_use]
extern crate stylo_values_core;
pub use stylo_values_core::{
    pref, size_of_test, trivial_to_animated_value, trivial_to_resolved_value,
    try_match_ident_ignore_ascii_case,
};

#[allow(non_camel_case_types)]
pub mod values;

include!(concat!(env!("OUT_DIR"), "/domain_props.rs"));
