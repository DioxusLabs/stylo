/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

// This file is a Mako template: http://www.makotemplates.org/

<%namespace name="helpers" file="/helpers.mako.rs" />

/// Generated longhand types, parsers, and initial values for domain `${domain}`.
#[allow(missing_docs)]
pub mod longhands {
<%
    for longhand in domain_longhands:
        helpers.longhand_types_mod(longhand)
%>
}

/// Generated style structs for domain `${domain}`.
#[cfg(feature = "servo")]
#[allow(missing_docs)]
pub mod style_structs {
    #[allow(unused_imports)]
    use rustc_hash::FxHasher;
    #[allow(unused_imports)]
    use super::longhands;
    #[allow(unused_imports)]
    use std::hash::{Hash, Hasher};
    #[allow(unused_imports)]
    use crate::logical_geometry::PhysicalSide;
    #[allow(unused_imports)]
    use crate::values::specified::color::ColorSchemeFlags;
    #[allow(unused_imports)]
    use crate::derives::*;

    <%def name="impl_physical_sides(ident, props)">
        /// Gets the value of the longhand of `${ident}` on the `s` side`.
        pub fn get_${ident}(&self, s: PhysicalSide) -> &longhands::${data.longhands_by_name[props[0]].ident}::computed_value::T {
            match s {
                PhysicalSide::Top => &self.${data.longhands_by_name[props[0]].ident},
                PhysicalSide::Right => &self.${data.longhands_by_name[props[1]].ident},
                PhysicalSide::Bottom => &self.${data.longhands_by_name[props[2]].ident},
                PhysicalSide::Left => &self.${data.longhands_by_name[props[3]].ident},
            }
        }
        /// Sets the value of the longhand of `${ident}` on the `s` side to `v`.
        pub fn set_${ident}(&mut self, s: PhysicalSide, v: longhands::${data.longhands_by_name[props[0]].ident}::computed_value::T) {
            match s {
                PhysicalSide::Top => self.set_${data.longhands_by_name[props[0]].ident}(v),
                PhysicalSide::Right => self.set_${data.longhands_by_name[props[1]].ident}(v),
                PhysicalSide::Bottom => self.set_${data.longhands_by_name[props[2]].ident}(v),
                PhysicalSide::Left => self.set_${data.longhands_by_name[props[3]].ident}(v),
            }
        }
    </%def>

    % for style_struct in domain_style_structs:
        % if style_struct.name == "Font":
        #[derive(Clone, Debug, Deserialize, MallocSizeOf, Serialize)]
        % else:
        #[derive(Clone, Debug, MallocSizeOf, PartialEq)]
        % endif
        /// The ${style_struct.name} style struct.
        pub struct ${style_struct.name} {
            % for longhand in style_struct.longhands:
                % if not longhand.logical:
                    /// The ${longhand.name} computed value.
                    pub ${longhand.ident}: longhands::${longhand.ident}::computed_value::T,
                % endif
            % endfor
            % if style_struct.name == "Font":
                /// The font hash, used for font caching.
                pub hash: u64,
            % endif
        }
        % if style_struct.name == "Font":
        impl PartialEq for Font {
            fn eq(&self, other: &Font) -> bool {
                self.hash == other.hash
                % for longhand in style_struct.longhands:
                    && self.${longhand.ident} == other.${longhand.ident}
                % endfor
            }
        }
        % endif

        impl ${style_struct.name} {
            % for longhand in style_struct.longhands:
                % if not longhand.logical:
                    /// Set ${longhand.name}.
                    #[allow(non_snake_case)]
                    #[inline]
                    pub fn set_${longhand.ident}(&mut self, v: longhands::${longhand.ident}::computed_value::T) {
                        self.${longhand.ident} = v;
                    }
                    /// Set ${longhand.name} from other struct.
                    #[allow(non_snake_case, clippy::clone_on_copy)]
                    #[inline]
                    pub fn copy_${longhand.ident}_from(&mut self, other: &Self) {
                        self.${longhand.ident} = other.${longhand.ident}.clone();
                    }
                    /// Reset ${longhand.name} from the initial struct.
                    #[allow(non_snake_case)]
                    #[inline]
                    pub fn reset_${longhand.ident}(&mut self, other: &Self) {
                        self.copy_${longhand.ident}_from(other)
                    }

                    % if longhand.has_borrowed_getter():
                    /// Get a reference to the computed value for ${longhand.name}.
                    #[allow(non_snake_case)]
                    #[inline]
                    pub fn get_${longhand.ident}(&self) -> &longhands::${longhand.ident}::computed_value::T {
                        &self.${longhand.ident}
                    }
                    % endif

                    /// Clone the computed value for ${longhand.name}. Prefer
                    /// `get_${longhand.ident}` where a reference is enough.
                    #[allow(non_snake_case, clippy::clone_on_copy)]
                    #[inline]
                    pub fn slow_clone_${longhand.ident}(&self) -> longhands::${longhand.ident}::computed_value::T {
                        self.${longhand.ident}.clone()
                    }

                    /// Whether `self` and `other` have the same computed value for ${longhand.name}.
                    #[allow(non_snake_case)]
                    #[inline]
                    pub fn ${longhand.ident}_equals(&self, other: &Self) -> bool {
                        self.${longhand.ident} == other.${longhand.ident}
                    }
                % endif
                % if longhand.vector and longhand.vector.need_index:
                    /// If this longhand is indexed, get the number of elements.
                    #[allow(non_snake_case)]
                    pub fn ${longhand.ident}_count(&self) -> usize {
                        self.${longhand.ident}.0.len()
                    }

                    /// If this longhand is indexed, get the element at given
                    /// index.
                    #[allow(non_snake_case)]
                    pub fn ${longhand.ident}_at(&self, index: usize)
                        -> longhands::${longhand.ident}::computed_value::SingleComputedValue {
                        self.${longhand.ident}.0[index].clone()
                    }
                % endif
            % endfor
            % if style_struct.name == "Font":
                /// Computes a font hash in order to be able to cache fonts
                /// effectively in GFX and layout.
                pub fn compute_font_hash(&mut self) {
                    let mut hasher: FxHasher = Default::default();
                    self.font_weight.hash(&mut hasher);
                    self.font_width.hash(&mut hasher);
                    self.font_style.hash(&mut hasher);
                    self.font_family.hash(&mut hasher);
                    self.hash = hasher.finish()
                }
                /// Create a new Font with the initial values of all members.
                pub fn initial_values() -> Self {
                    Self {
                        % for longhand in style_struct.longhands:
                            % if not longhand.logical:
                                ${longhand.ident}: longhands::${longhand.ident}::get_initial_value(),
                            % endif
                        % endfor
                        hash: 0,
                    }
                 }
            % elif style_struct.name == "InheritedUI":
                /// Returns the ColorSchemeFlags corresponding to the value of `color-scheme`.
                #[inline]
                pub fn color_scheme_bits(&self) -> ColorSchemeFlags {
                    self.color_scheme.bits
                }
            % elif style_struct.name == "Margin":
                ${impl_physical_sides("margin", ["margin-top", "margin-right", "margin-bottom", "margin-left"])}
            % elif style_struct.name == "Position":
                ${impl_physical_sides("inset", ["top", "right", "bottom", "left"])}
                /// Sets the computed justify-items value without changing the specified value.
                pub fn set_computed_justify_items(&mut self, v: crate::values::specified::JustifyItems) {
                    debug_assert_ne!(v, crate::values::specified::JustifyItems::legacy());
                    self.justify_items.computed = v;
                }
            % endif
        }
    % endfor
}

#[cfg(feature = "servo")]
#[allow(missing_docs)]
pub mod style_struct_iters {
    #[allow(unused_imports)]
    use super::{longhands, style_structs};

% for style_struct in domain_style_structs:
    impl style_structs::${style_struct.name} {
        % for longhand in style_struct.longhands:
            % if longhand.vector and longhand.vector.need_index:
                /// Iterate over the values of ${longhand.name}.
                #[allow(non_snake_case)]
                #[inline]
                pub fn ${longhand.ident}_iter(&self) -> ${longhand.camel_case}Iter<'_> {
                    ${longhand.camel_case}Iter {
                        style_struct: self,
                        current: 0,
                        max: self.${longhand.ident}_count(),
                    }
                }

                /// Get a value mod `index` for the property ${longhand.name}.
                #[allow(non_snake_case)]
                #[inline]
                pub fn ${longhand.ident}_mod(&self, index: usize)
                    -> longhands::${longhand.ident}::computed_value::SingleComputedValue {
                    self.${longhand.ident}_at(index % self.${longhand.ident}_count())
                }
            % endif
        % endfor

        % if style_struct.name == "UI":
            /// Returns whether there is any animation specified with
            /// animation-name other than `none`.
            pub fn specifies_animations(&self) -> bool {
                self.animation_name_iter().any(|name| !name.is_none())
            }

            /// Returns whether there are any transitions specified.
            #[cfg(feature = "servo")]
            pub fn specifies_transitions(&self) -> bool {
                (0..self.transition_property_count()).any(|index| {
                    let combined_duration =
                        self.transition_duration_mod(index).seconds().max(0.) +
                        self.transition_delay_mod(index).seconds();
                    combined_duration > 0.
                })
            }

            /// Returns whether animation-timeline is initial value. We need this information to
            /// resolve animation-duration.
            #[cfg(feature = "servo")]
            pub fn has_initial_animation_timeline(&self) -> bool {
                self.animation_timeline_count() == 1 && self.animation_timeline_at(0).is_auto()
            }

            /// Returns true if animation properties are equal between styles, but without
            /// considering keyframe data and animation-timeline.
            #[cfg(feature = "servo")]
            pub fn animations_equals(&self, other: &Self) -> bool {
                self.animation_name_iter().eq(other.animation_name_iter()) &&
                self.animation_composition_iter().eq(other.animation_composition_iter()) &&
                self.animation_delay_iter().eq(other.animation_delay_iter()) &&
                self.animation_direction_iter().eq(other.animation_direction_iter()) &&
                self.animation_duration_iter().eq(other.animation_duration_iter()) &&
                self.animation_fill_mode_iter().eq(other.animation_fill_mode_iter()) &&
                self.animation_iteration_count_iter().eq(other.animation_iteration_count_iter()) &&
                self.animation_play_state_iter().eq(other.animation_play_state_iter()) &&
                self.animation_timing_function_iter().eq(other.animation_timing_function_iter())
            }
        % elif style_struct.name == "Column":
            /// Whether this is a multicol style.
            #[cfg(feature = "servo")]
            pub fn is_multicol(&self) -> bool {
                !self.column_width.is_auto() || !self.column_count.is_auto()
            }
        % endif
    }

    % for longhand in style_struct.longhands:
        % if longhand.vector and longhand.vector.need_index:
            /// An iterator over the values of the ${longhand.name} properties.
            pub struct ${longhand.camel_case}Iter<'a> {
                style_struct: &'a style_structs::${style_struct.name},
                current: usize,
                max: usize,
            }

            impl<'a> Iterator for ${longhand.camel_case}Iter<'a> {
                type Item = longhands::${longhand.ident}::computed_value::SingleComputedValue;

                fn next(&mut self) -> Option<Self::Item> {
                    self.current += 1;
                    if self.current <= self.max {
                        Some(self.style_struct.${longhand.ident}_at(self.current - 1))
                    } else {
                        None
                    }
                }
            }
        % endif
    % endfor
% endfor
}
