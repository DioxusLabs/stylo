/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

<%namespace name="helpers" file="/helpers.mako.rs" />

<%
    from data import SYSTEM_FONT_LONGHANDS, to_camel_case
    from itertools import groupby
%>

#[cfg(feature = "gecko")] use crate::gecko_bindings::structs::NonCustomCSSPropertyId;
use crate::properties::{
    longhands::{
        self, display::computed_value::T as Display,
        visibility::computed_value::T as Visibility,
    },
    CSSWideKeyword, LonghandId,
    PropertyDeclaration, PropertyDeclarationId,
};
#[cfg(feature = "gecko")] use crate::properties::{
    gecko,
    longhands::content_visibility::computed_value::T as ContentVisibility,
    NonCustomPropertyId,
};
use std::ptr;
use std::mem;
use crate::FxHashMap;
use super::ComputedValues;
#[cfg(feature = "servo")] use crate::context::SharedStyleContext;
use crate::derives::*;
use crate::properties::OwnedPropertyDeclarationId;
use crate::dom::AttributeTracker;
use crate::values::animated::{Animate, Procedure, ToAnimatedValue, ToAnimatedZero};
use crate::values::animated::effects::AnimatedFilter;
#[cfg(feature = "gecko")] use crate::values::computed::TransitionProperty;
use crate::values::computed::{ClipRect, Context};
use crate::values::computed::ToComputedValue;
use crate::values::distance::{ComputeSquaredDistance, SquaredDistance};
use crate::values::generics::effects::Filter;
use void::{self, Void};
use crate::properties_and_values::value::CustomAnimatedValue;
use debug_unreachable::debug_unreachable;

/// Convert NonCustomCSSPropertyId to TransitionProperty
#[cfg(feature = "gecko")]
#[allow(non_upper_case_globals)]
impl From<NonCustomCSSPropertyId> for TransitionProperty {
    fn from(property: NonCustomCSSPropertyId) -> TransitionProperty {
        TransitionProperty::NonCustom(NonCustomPropertyId::from_noncustomcsspropertyid(property).unwrap())
    }
}

/// A collection of AnimationValue that were composed on an element.
/// This HashMap stores the values that are the last AnimationValue to be
/// composed for each TransitionProperty.
pub type AnimationValueMap = FxHashMap<OwnedPropertyDeclarationId, AnimationValue>;

/// An enum to represent a single computed value belonging to an animated
/// property in order to be interpolated with another one. When interpolating,
/// both values need to belong to the same property.
#[derive(Debug, MallocSizeOf)]
#[repr(u16)]
pub enum AnimationValue {
    % for prop in data.longhands:
    /// `${prop.name}`
    % if prop.animatable and not prop.logical:
    ${prop.camel_case}(${prop.animated_type()}),
    % else:
    ${prop.camel_case}(Void),
    % endif
    % endfor
    /// A custom property.
    Custom(CustomAnimatedValue),
}

<%
    animated = []
    unanimated = []
    animated_with_logical = []
    for prop in data.longhands:
        if prop.animatable:
            animated_with_logical.append(prop)
        if prop.animatable and not prop.logical:
            animated.append(prop)
        else:
            unanimated.append(prop)
%>

#[repr(C)]
struct AnimationValueVariantRepr<T> {
    tag: u16,
    value: T,
}

#[inline]
unsafe fn write_anim_value<T>(tag: u16, value: T) -> AnimationValue {
    unsafe {
        let mut out = mem::MaybeUninit::uninit();
        ptr::write(
            out.as_mut_ptr() as *mut AnimationValueVariantRepr<T>,
            AnimationValueVariantRepr { tag, value },
        );
        out.assume_init()
    }
}

use super::write_decl_value;

unsafe fn anim_clone_unreachable(_: &AnimationValue, _: u16) -> AnimationValue {
    unsafe { debug_unreachable!() }
}

unsafe fn anim_clone_trampoline<T: Clone>(this: &AnimationValue, tag: u16) -> AnimationValue {
    unsafe {
        let repr = &*(this as *const _ as *const AnimationValueVariantRepr<T>);
        write_anim_value(tag, repr.value.clone())
    }
}

unsafe fn anim_eq_unreachable(_: &AnimationValue, _: &AnimationValue) -> bool {
    unsafe { debug_unreachable!() }
}

unsafe fn anim_eq_trampoline<T: PartialEq>(a: &AnimationValue, b: &AnimationValue) -> bool {
    unsafe {
        let a = &*(a as *const _ as *const AnimationValueVariantRepr<T>);
        let b = &*(b as *const _ as *const AnimationValueVariantRepr<T>);
        a.value == b.value
    }
}

unsafe fn anim_uncompute_unreachable(_: &AnimationValue, _: u16) -> PropertyDeclaration {
    unsafe { debug_unreachable!() }
}

unsafe fn anim_uncompute_discrete<Base: ToComputedValue>(
    this: &AnimationValue,
    tag: u16,
) -> PropertyDeclaration {
    unsafe {
        let repr = &*(this as *const _ as *const AnimationValueVariantRepr<Base::ComputedValue>);
        write_decl_value(tag, Base::from_computed_value(&repr.value))
    }
}

unsafe fn anim_uncompute_discrete_boxed<Base: ToComputedValue>(
    this: &AnimationValue,
    tag: u16,
) -> PropertyDeclaration {
    unsafe {
        let repr = &*(this as *const _ as *const AnimationValueVariantRepr<Base::ComputedValue>);
        write_decl_value(tag, Box::new(Base::from_computed_value(&repr.value)))
    }
}

unsafe fn anim_uncompute_interp<Base: ToComputedValue>(
    this: &AnimationValue,
    tag: u16,
) -> PropertyDeclaration
where
    Base::ComputedValue: ToAnimatedValue,
    <Base::ComputedValue as ToAnimatedValue>::AnimatedValue: Clone,
{
    unsafe {
        let repr = &*(this as *const _
            as *const AnimationValueVariantRepr<<Base::ComputedValue as ToAnimatedValue>::AnimatedValue>);
        let computed = ToAnimatedValue::from_animated_value(repr.value.clone());
        write_decl_value(tag, Base::from_computed_value(&computed))
    }
}

unsafe fn anim_uncompute_interp_boxed<Base: ToComputedValue>(
    this: &AnimationValue,
    tag: u16,
) -> PropertyDeclaration
where
    Base::ComputedValue: ToAnimatedValue,
    <Base::ComputedValue as ToAnimatedValue>::AnimatedValue: Clone,
{
    unsafe {
        let repr = &*(this as *const _
            as *const AnimationValueVariantRepr<<Base::ComputedValue as ToAnimatedValue>::AnimatedValue>);
        let computed = ToAnimatedValue::from_animated_value(repr.value.clone());
        write_decl_value(tag, Box::new(Base::from_computed_value(&computed)))
    }
}

unsafe fn anim_from_decl_none(
    _: &PropertyDeclaration,
    _: LonghandId,
    _: &mut Context,
    _: &ComputedValues,
) -> Option<AnimationValue> {
    None
}

unsafe fn anim_from_decl_discrete<Base: ToComputedValue, const INHERIT: bool>(
    decl: &PropertyDeclaration,
    longhand_id: LonghandId,
    context: &mut Context,
    _style: &ComputedValues,
) -> Option<AnimationValue> {
    unsafe {
        let repr = &*(decl as *const _ as *const super::PropertyDeclarationVariantRepr<Base>);
        context.for_non_inherited_property = !INHERIT;
        let value = repr.value.to_computed_value(context);
        let tag = longhand_id.to_physical(context.builder.writing_mode) as u16;
        Some(write_anim_value(tag, value))
    }
}

unsafe fn anim_from_decl_discrete_boxed<Base: ToComputedValue, const INHERIT: bool>(
    decl: &PropertyDeclaration,
    longhand_id: LonghandId,
    context: &mut Context,
    _style: &ComputedValues,
) -> Option<AnimationValue> {
    unsafe {
        let repr = &*(decl as *const _ as *const super::PropertyDeclarationVariantRepr<Box<Base>>);
        context.for_non_inherited_property = !INHERIT;
        let value = (*repr.value).to_computed_value(context);
        let tag = longhand_id.to_physical(context.builder.writing_mode) as u16;
        Some(write_anim_value(tag, value))
    }
}

unsafe fn anim_from_decl_interp<Base: ToComputedValue, const INHERIT: bool>(
    decl: &PropertyDeclaration,
    longhand_id: LonghandId,
    context: &mut Context,
    style: &ComputedValues,
) -> Option<AnimationValue>
where
    Base::ComputedValue: ToAnimatedValue,
{
    unsafe {
        let repr = &*(decl as *const _ as *const super::PropertyDeclarationVariantRepr<Base>);
        context.for_non_inherited_property = !INHERIT;
        let value = repr.value.to_computed_value(context);
        let value = value.to_animated_value(&crate::values::animated::Context { style });
        let tag = longhand_id.to_physical(context.builder.writing_mode) as u16;
        Some(write_anim_value(tag, value))
    }
}

unsafe fn anim_from_decl_interp_boxed<Base: ToComputedValue, const INHERIT: bool>(
    decl: &PropertyDeclaration,
    longhand_id: LonghandId,
    context: &mut Context,
    style: &ComputedValues,
) -> Option<AnimationValue>
where
    Base::ComputedValue: ToAnimatedValue,
{
    unsafe {
        let repr = &*(decl as *const _ as *const super::PropertyDeclarationVariantRepr<Box<Base>>);
        context.for_non_inherited_property = !INHERIT;
        let value = (*repr.value).to_computed_value(context);
        let value = value.to_animated_value(&crate::values::animated::Context { style });
        let tag = longhand_id.to_physical(context.builder.writing_mode) as u16;
        Some(write_anim_value(tag, value))
    }
}

% if engine == "servo":
unsafe fn anim_field_always_equal(_: *const u8, _: *const u8) -> bool {
    true
}

unsafe fn anim_field_eq_trampoline<T: PartialEq>(a: *const u8, b: *const u8) -> bool {
    unsafe { *(a as *const T) == *(b as *const T) }
}

unsafe fn anim_from_computed_none(
    _: *const u8,
    _: u16,
    _: &ComputedValues,
) -> Option<AnimationValue> {
    None
}

unsafe fn anim_from_computed_discrete<T: Clone>(
    ptr: *const u8,
    tag: u16,
    _: &ComputedValues,
) -> Option<AnimationValue> {
    unsafe { Some(write_anim_value(tag, (&*(ptr as *const T)).clone())) }
}

unsafe fn anim_from_computed_interp<T: Clone + ToAnimatedValue>(
    ptr: *const u8,
    tag: u16,
    style: &ComputedValues,
) -> Option<AnimationValue> {
    unsafe {
        let computed = (&*(ptr as *const T)).clone();
        let animated = computed.to_animated_value(&crate::values::animated::Context { style });
        Some(write_anim_value(tag, animated))
    }
}

unsafe fn anim_set_servo_unreachable(_: &AnimationValue, _: *mut u8) {
    unreachable!()
}

unsafe fn anim_set_servo_discrete<T: Clone>(this: &AnimationValue, dst: *mut u8) {
    unsafe {
        let repr = &*(this as *const _ as *const AnimationValueVariantRepr<T>);
        *(dst as *mut T) = repr.value.clone();
    }
}

unsafe fn anim_set_servo_interp<T: ToAnimatedValue>(this: &AnimationValue, dst: *mut u8)
where
    T::AnimatedValue: Clone,
{
    unsafe {
        let repr = &*(this as *const _ as *const AnimationValueVariantRepr<T::AnimatedValue>);
        *(dst as *mut T) = ToAnimatedValue::from_animated_value(repr.value.clone());
    }
}
% else:
fn anim_always_equal(_: &ComputedValues, _: &ComputedValues) -> bool {
    true
}

fn anim_from_computed_none(_: &ComputedValues, _: &ComputedValues) -> Option<AnimationValue> {
    None
}
% endif

unsafe fn anim_animate_unreachable(
    _: &AnimationValue,
    _: &AnimationValue,
    _: u16,
    _: Procedure,
) -> Result<AnimationValue, ()> {
    unsafe { debug_unreachable!() }
}

unsafe fn anim_animate_discrete_trampoline<T: Clone>(
    a: &AnimationValue,
    b: &AnimationValue,
    tag: u16,
    procedure: Procedure,
) -> Result<AnimationValue, ()> {
    unsafe {
        let a = &*(a as *const _ as *const AnimationValueVariantRepr<T>);
        let b = &*(b as *const _ as *const AnimationValueVariantRepr<T>);
        let value = animate_discrete(&a.value, &b.value, procedure)?;
        Ok(write_anim_value(tag, value))
    }
}

unsafe fn anim_animate_interp_trampoline<T: Animate>(
    a: &AnimationValue,
    b: &AnimationValue,
    tag: u16,
    procedure: Procedure,
) -> Result<AnimationValue, ()> {
    unsafe {
        let a = &*(a as *const _ as *const AnimationValueVariantRepr<T>);
        let b = &*(b as *const _ as *const AnimationValueVariantRepr<T>);
        let value = a.value.animate(&b.value, procedure)?;
        Ok(write_anim_value(tag, value))
    }
}

unsafe fn anim_distance_none(_: &AnimationValue, _: &AnimationValue) -> Result<SquaredDistance, ()> {
    Err(())
}

unsafe fn anim_distance_trampoline<T: ComputeSquaredDistance>(
    a: &AnimationValue,
    b: &AnimationValue,
) -> Result<SquaredDistance, ()> {
    unsafe {
        let a = &*(a as *const _ as *const AnimationValueVariantRepr<T>);
        let b = &*(b as *const _ as *const AnimationValueVariantRepr<T>);
        a.value.compute_squared_distance(&b.value)
    }
}

unsafe fn anim_zero_none(_: &AnimationValue, _: u16) -> Result<AnimationValue, ()> {
    Err(())
}

unsafe fn anim_zero_trampoline<T: ToAnimatedZero>(
    this: &AnimationValue,
    tag: u16,
) -> Result<AnimationValue, ()> {
    unsafe {
        let repr = &*(this as *const _ as *const AnimationValueVariantRepr<T>);
        Ok(write_anim_value(tag, repr.value.to_animated_zero()?))
    }
}

impl Clone for AnimationValue {
    #[inline]
    fn clone(&self) -> Self {
        <%
            [copy, others] = [list(g) for _, g in groupby(animated, key=lambda x: not x.specified_is_copy())]
        %>

        let self_tag = unsafe { *(self as *const _ as *const u16) };
        if self_tag <= LonghandId::${copy[-1].camel_case} as u16 {
            #[derive(Clone, Copy)]
            #[repr(u16)]
            enum CopyVariants {
                % for prop in copy:
                _${prop.camel_case}(${prop.animated_type()}),
                % endfor
            }

            unsafe {
                let mut out = mem::MaybeUninit::uninit();
                ptr::write(
                    out.as_mut_ptr() as *mut CopyVariants,
                    *(self as *const _ as *const CopyVariants),
                );
                return out.assume_init();
            }
        }

        self.clone_non_copy(self_tag)
    }
}

impl AnimationValue {
    #[inline(never)]
    fn clone_non_copy(&self, self_tag: u16) -> Self {
        if let AnimationValue::Custom(ref animated_value) = *self {
            return AnimationValue::Custom(animated_value.clone());
        }
        static ANIM_CLONE: [unsafe fn(&AnimationValue, u16) -> AnimationValue;
            super::property_counts::LONGHANDS] = [
            % for prop in data.longhands:
            % if prop.animatable and not prop.logical and not prop.specified_is_copy():
            anim_clone_trampoline::<${prop.animated_type()}>,
            % else:
            anim_clone_unreachable,
            % endif
            % endfor
        ];
        unsafe { (ANIM_CLONE[self_tag as usize])(self, self_tag) }
    }
}

impl PartialEq for AnimationValue {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            let this_tag = *(self as *const _ as *const u16);
            let other_tag = *(other as *const _ as *const u16);
            if this_tag != other_tag {
                return false;
            }
            self.eq_same_tag(other, this_tag)
        }
    }
}

impl AnimationValue {
    #[inline(never)]
    unsafe fn eq_same_tag(&self, other: &Self, tag: u16) -> bool {
        if let AnimationValue::Custom(ref this) = *self {
            let other_repr = unsafe {
                &*(other as *const _ as *const AnimationValueVariantRepr<CustomAnimatedValue>)
            };
            return *this == other_repr.value;
        }
        static ANIM_EQ: [unsafe fn(&AnimationValue, &AnimationValue) -> bool;
            super::property_counts::LONGHANDS] = [
            % for prop in data.longhands:
            % if prop.animatable and not prop.logical:
            anim_eq_trampoline::<${prop.animated_type()}>,
            % else:
            anim_eq_unreachable,
            % endif
            % endfor
        ];
        unsafe { (ANIM_EQ[tag as usize])(self, other) }
    }

    /// Returns the longhand id this animated value corresponds to.
    #[inline]
    pub fn id(&self) -> PropertyDeclarationId<'_> {
        if let AnimationValue::Custom(animated_value) = self {
            return PropertyDeclarationId::Custom(&animated_value.name);
        }

        let tag = unsafe { *(self as *const _ as *const u16) };
        debug_assert!((tag as usize) < super::property_counts::LONGHANDS);
        let id = unsafe { *(self as *const _ as *const LonghandId) };
        PropertyDeclarationId::Longhand(id)
    }

    /// Returns whether this value is interpolable with another one.
    pub fn interpolable_with(&self, other: &Self) -> bool {
        self.animate(other, Procedure::Interpolate { progress: 0.5 }).is_ok()
    }

    /// "Uncompute" this animation value in order to be used inside the CSS
    /// cascade.
    pub fn uncompute(&self) -> PropertyDeclaration {
        if let AnimationValue::Custom(ref animated_value) = *self {
            return animated_value.to_declaration();
        }
        static ANIM_UNCOMPUTE: [unsafe fn(&AnimationValue, u16) -> PropertyDeclaration;
            super::property_counts::LONGHANDS] = [
            % for prop in data.longhands:
            % if prop.animatable and not prop.logical:
                <%
                    fn_name = "anim_uncompute_" + ("interp" if prop.animation_type != "discrete" else "discrete") + ("_boxed" if prop.boxed else "")
                %>
                ${fn_name}::<${prop.base_type()}>,
            % else:
                anim_uncompute_unreachable,
            % endif
            % endfor
        ];
        let tag = unsafe { *(self as *const _ as *const u16) };
        unsafe { (ANIM_UNCOMPUTE[tag as usize])(self, tag) }
    }

    /// Construct an AnimationValue from a property declaration.
    pub fn from_declaration(
        decl: &PropertyDeclaration,
        context: &mut Context,
        style: &ComputedValues,
        initial: &ComputedValues,
        attribute_tracker: &mut AttributeTracker,
    ) -> Option<Self> {
        let tag = unsafe { *(decl as *const _ as *const u16) };
        if (tag as usize) < super::property_counts::LONGHANDS {
            static ANIM_FROM_DECL: [unsafe fn(
                &PropertyDeclaration,
                LonghandId,
                &mut Context,
                &ComputedValues,
            ) -> Option<AnimationValue>;
                super::property_counts::LONGHANDS] = [
                % for prop in data.longhands:
                % if prop.animatable:
                    <%
                        inh = "true" if prop.style_struct.inherited else "false"
                        to_anim = prop.animation_type not in ["discrete", "none"]
                        fn_name = "anim_from_decl_" + ("interp" if to_anim else "discrete") + ("_boxed" if prop.boxed else "")
                    %>
                    % if prop.ident in SYSTEM_FONT_LONGHANDS and engine == "gecko":
                    |decl, id, context, style| unsafe {
                        let repr = &*(decl as *const _ as *const super::PropertyDeclarationVariantRepr<${prop.specified_type()}>);
                        if let Some(sf) = repr.value.get_system() {
                            gecko::system_font::resolve_system_font(sf, context)
                        }
                        ${fn_name}::<${prop.base_type()}, ${inh}>(decl, id, context, style)
                    },
                    % else:
                    ${fn_name}::<${prop.base_type()}, ${inh}>,
                    % endif
                % else:
                    anim_from_decl_none,
                % endif
                % endfor
            ];
            let id = unsafe { *(&tag as *const u16 as *const LonghandId) };
            return unsafe { (ANIM_FROM_DECL[tag as usize])(decl, id, context, style) };
        }

        match *decl {
            PropertyDeclaration::CSSWideKeyword(ref declaration) => {
                let physical = declaration.id.to_physical(context.builder.writing_mode);
                let source = match declaration.keyword {
                    CSSWideKeyword::Initial => initial,
                    CSSWideKeyword::Inherit => context.builder.inherited_style,
                    CSSWideKeyword::Unset
                    | CSSWideKeyword::Revert
                    | CSSWideKeyword::RevertRule
                    | CSSWideKeyword::RevertLayer => {
                        if physical.inherited() {
                            context.builder.inherited_style
                        } else {
                            initial
                        }
                    },
                };
                Self::from_computed_values_for_longhand(physical, source, style)
            },
            PropertyDeclaration::WithVariables(ref declaration) => {
                let mut cache = Default::default();
                let substituted = {
                    let substitution_functions = &context.style().substitution_functions();

                    debug_assert!(
                        context.builder.stylist.is_some(),
                        "Need a Stylist to substitute variables!"
                    );
                    declaration.value.substitute_variables(
                        declaration.id,
                        substitution_functions,
                        context.builder.stylist.unwrap(),
                        context,
                        &mut cache,
                        attribute_tracker,
                    )
                };
                AnimationValue::from_declaration(
                    &substituted,
                    context,
                    style,
                    initial,
                    attribute_tracker,
                )
            },
            PropertyDeclaration::Custom(ref declaration) => {
                Some(AnimationValue::Custom(CustomAnimatedValue::from_declaration(
                    declaration,
                    context,
                )?))
            },
            _ => unsafe { debug_unreachable!() },
        }
    }

    /// Returns whether the animated value of `property` is different in `before` and `after`, in
    /// order to determine whether a transition should be started.
    /// NOTE(emilio): We don't need to convert to animated values here, if the computed value is
    /// different the animated value should be different too.
    pub fn is_different_for(
        property: PropertyDeclarationId,
        before: &ComputedValues,
        after: &ComputedValues,
    ) -> bool {
        let longhand = match property {
            PropertyDeclarationId::Longhand(id) => id,
            PropertyDeclarationId::Custom(name) => {
                // FIXME(bug 1869476): This should use a stylist to determine whether the name
                // corresponds to an inherited custom property and then choose the
                // inherited/non_inherited map accordingly.
                let before = before.custom_properties();
                let before_value = before.inherited.get(name).or_else(|| before.non_inherited.get(name));
                let after = after.custom_properties();
                let after_value = after.inherited.get(name).or_else(|| after.non_inherited.get(name));
                return before_value != after_value
            }
        };

        % if engine == "servo":
        static ANIM_EQUALS: [unsafe fn(*const u8, *const u8) -> bool;
            super::property_counts::LONGHANDS] = [
            % for prop in data.longhands:
            % if prop.animatable and not prop.logical:
            anim_field_eq_trampoline::<longhands::${prop.ident}::computed_value::T>,
            % else:
            anim_field_always_equal,
            % endif
            % endfor
        ];
        let Some(a) = (unsafe { super::try_computed_field_ptr(before, longhand) }) else {
            return false;
        };
        let b = unsafe { super::computed_field_ptr(after, longhand) };
        unsafe { !(ANIM_EQUALS[longhand as usize])(a, b) }
        % else:
        static ANIM_EQUALS: [fn(&ComputedValues, &ComputedValues) -> bool;
            super::property_counts::LONGHANDS] = [
            % for prop in data.longhands:
            % if prop.animatable and not prop.logical:
            ComputedValues::${prop.ident}_equals,
            % else:
            anim_always_equal,
            % endif
            % endfor
        ];
        !(ANIM_EQUALS[longhand as usize])(before, after)
        % endif
    }

    fn from_computed_values_for_longhand(
        property: LonghandId,
        source: &ComputedValues,
        anim_style: &ComputedValues,
    ) -> Option<Self> {
        % if engine == "servo":
        static ANIM_FROM_COMPUTED: [unsafe fn(
            *const u8,
            u16,
            &ComputedValues,
        ) -> Option<AnimationValue>; super::property_counts::LONGHANDS] = [
            % for prop in data.longhands:
            % if prop.animatable and not prop.logical:
                % if prop.animation_type == "discrete":
                anim_from_computed_discrete::<longhands::${prop.ident}::computed_value::T>,
                % else:
                anim_from_computed_interp::<longhands::${prop.ident}::computed_value::T>,
                % endif
            % else:
                anim_from_computed_none,
            % endif
            % endfor
        ];
        let ptr = unsafe { super::try_computed_field_ptr(source, property) }?;
        unsafe { (ANIM_FROM_COMPUTED[property as usize])(ptr, property as u16, anim_style) }
        % else:
        static ANIM_FROM_COMPUTED: [fn(&ComputedValues, &ComputedValues) -> Option<AnimationValue>;
            super::property_counts::LONGHANDS] = [
            % for prop in data.longhands:
            % if prop.animatable and not prop.logical:
                % if prop.animation_type == "discrete":
                |s, _| Some(AnimationValue::${prop.camel_case}(s.slow_clone_${prop.ident}())),
                % else:
                |s, a| Some(AnimationValue::${prop.camel_case}(
                    s.slow_clone_${prop.ident}().to_animated_value(&crate::values::animated::Context { style: a })
                )),
                % endif
            % else:
                anim_from_computed_none,
            % endif
            % endfor
        ];
        (ANIM_FROM_COMPUTED[property as usize])(source, anim_style)
        % endif
    }

    /// Get an AnimationValue for an declaration id from a given computed values.
    pub fn from_computed_values(
        property: PropertyDeclarationId,
        style: &ComputedValues,
    ) -> Option<Self> {
        let property = match property {
            PropertyDeclarationId::Longhand(id) => id,
            PropertyDeclarationId::Custom(name) => {
                // FIXME(bug 1869476): This should use a stylist to determine whether the name
                // corresponds to an inherited custom property and then choose the
                // inherited/non_inherited map accordingly.
                let p = &style.custom_properties();
                let value = p.inherited.get(name).or_else(|| p.non_inherited.get(name));
                return Some(AnimationValue::Custom(CustomAnimatedValue::from_computed(name, value)))
            }
        };
        Self::from_computed_values_for_longhand(property, style, style)
    }

    /// Update `style` with the value of this `AnimationValue`.
    ///
    /// SERVO ONLY: This doesn't properly handle things like updating 'em' units
    /// when animated font-size.
    #[cfg(feature = "servo")]
    pub fn set_in_style_for_servo(&self, style: &mut ComputedValues, context: &SharedStyleContext) {
        if let AnimationValue::Custom(CustomAnimatedValue { name, value }) = self {
            let registration = context.stylist.get_custom_property_registration(name);
            match value {
                Some(value) => style.custom_properties.insert(registration, name, value.clone()),
                None => style.custom_properties.remove(registration, name),
            }
            return;
        }
        if let AnimationValue::Display(ref value) = *self {
            let value: longhands::display::computed_value::T =
                ToAnimatedValue::from_animated_value(value.clone());
            style.mutate_box().set_display(value);
            return;
        }
        static ANIM_SET_SERVO: [unsafe fn(&AnimationValue, *mut u8);
            super::property_counts::LONGHANDS] = [
            % for prop in data.longhands:
            % if prop.animatable and not prop.logical:
                % if prop.animation_type != "discrete":
                anim_set_servo_interp::<longhands::${prop.ident}::computed_value::T>,
                % else:
                anim_set_servo_discrete::<longhands::${prop.ident}::computed_value::T>,
                % endif
            % else:
                anim_set_servo_unreachable,
            % endif
            % endfor
        ];
        let tag = unsafe { *(self as *const _ as *const u16) };
        let id = unsafe { *(&tag as *const u16 as *const LonghandId) };
        unsafe {
            let dst = super::computed_field_mut_ptr(style, id);
            (ANIM_SET_SERVO[tag as usize])(self, dst);
        }
    }
}

fn animate_discrete<T: Clone>(this: &T, other: &T, procedure: Procedure) -> Result<T, ()> {
    if let Procedure::Interpolate { progress } = procedure {
        Ok(if progress < 0.5 { this.clone() } else { other.clone() })
    } else {
        Err(())
    }
}

impl Animate for AnimationValue {
    fn animate(&self, other: &Self, procedure: Procedure) -> Result<Self, ()> {
        unsafe {
            let this_tag = *(self as *const _ as *const u16);
            let other_tag = *(other as *const _ as *const u16);
            if this_tag != other_tag {
                panic!("Unexpected AnimationValue::animate call");
            }
            if let AnimationValue::Custom(ref self_value) = *self {
                let AnimationValue::Custom(ref other_value) = *other else { unreachable!() };
                return Ok(AnimationValue::Custom(self_value.animate(other_value, procedure)?));
            }
            static ANIM_ANIMATE: [unsafe fn(
                &AnimationValue,
                &AnimationValue,
                u16,
                Procedure,
            ) -> Result<AnimationValue, ()>;
                super::property_counts::LONGHANDS] = [
                % for prop in data.longhands:
                % if prop.animatable and not prop.logical:
                    % if prop.animation_type == "discrete":
                    anim_animate_discrete_trampoline::<${prop.animated_type()}>,
                    % else:
                    anim_animate_interp_trampoline::<${prop.animated_type()}>,
                    % endif
                % else:
                    anim_animate_unreachable,
                % endif
                % endfor
            ];
            (ANIM_ANIMATE[this_tag as usize])(self, other, this_tag, procedure)
        }
    }
}

impl ComputeSquaredDistance for AnimationValue {
    fn compute_squared_distance(&self, other: &Self) -> Result<SquaredDistance, ()> {
        unsafe {
            let this_tag = *(self as *const _ as *const u16);
            let other_tag = *(other as *const _ as *const u16);
            if this_tag != other_tag {
                panic!("Unexpected AnimationValue::compute_squared_distance call");
            }
            if matches!(*self, AnimationValue::Custom(..)) {
                return Err(());
            }
            static ANIM_DISTANCE: [unsafe fn(
                &AnimationValue,
                &AnimationValue,
            ) -> Result<SquaredDistance, ()>;
                super::property_counts::LONGHANDS] = [
                % for prop in data.longhands:
                % if prop.animatable and not prop.logical and prop.animation_type != "discrete":
                anim_distance_trampoline::<${prop.animated_type()}>,
                % else:
                anim_distance_none,
                % endif
                % endfor
            ];
            (ANIM_DISTANCE[this_tag as usize])(self, other)
        }
    }
}

impl ToAnimatedZero for AnimationValue {
    #[inline]
    fn to_animated_zero(&self) -> Result<Self, ()> {
        if matches!(*self, AnimationValue::Custom(..)) {
            // TODO(bug 1869185): For some non-universal registered custom properties, it may make sense to implement this.
            return Err(());
        }
        static ANIM_ZERO: [unsafe fn(&AnimationValue, u16) -> Result<AnimationValue, ()>;
            super::property_counts::LONGHANDS] = [
            % for prop in data.longhands:
            % if prop.animatable and not prop.logical and prop.animation_type != "discrete":
            anim_zero_trampoline::<${prop.animated_type()}>,
            % else:
            anim_zero_none,
            % endif
            % endfor
        ];
        let tag = unsafe { *(self as *const _ as *const u16) };
        unsafe { (ANIM_ZERO[tag as usize])(self, tag) }
    }
}

/// <https://drafts.csswg.org/web-animations-1/#animating-visibility>
impl Animate for Visibility {
    #[inline]
    fn animate(&self, other: &Self, procedure: Procedure) -> Result<Self, ()> {
        match procedure {
            Procedure::Interpolate { .. } => {
                let (this_weight, other_weight) = procedure.weights();
                match (*self, *other) {
                    (Visibility::Visible, _) => {
                        Ok(if this_weight > 0.0 { *self } else { *other })
                    },
                    (_, Visibility::Visible) => {
                        Ok(if other_weight > 0.0 { *other } else { *self })
                    },
                    _ => Err(()),
                }
            },
            _ => Err(()),
        }
    }
}

impl ComputeSquaredDistance for Visibility {
    #[inline]
    fn compute_squared_distance(&self, other: &Self) -> Result<SquaredDistance, ()> {
        Ok(SquaredDistance::from_sqrt(if *self == *other { 0. } else { 1. }))
    }
}

impl ToAnimatedZero for Visibility {
    #[inline]
    fn to_animated_zero(&self) -> Result<Self, ()> {
        Err(())
    }
}

/// https://drafts.csswg.org/css-display-4/#display-animation
impl Animate for Display {
    #[inline]
    fn animate(&self, other: &Self, procedure: Procedure) -> Result<Self, ()> {
        match procedure {
            Procedure::Interpolate { progress } => {
                if !crate::pref!("layout.css.display-animations.enabled") {
                    return animate_discrete(self, other, procedure)
                };
                let (this_weight, other_weight) = procedure.weights();
                match (*self, *other) {
                    (_, Display::None) => Ok(if this_weight > 0.0 { *self } else { *other }),
                    (Display::None, _) => Ok(if other_weight > 0.0 { *other } else { *self }),
                    _ => Ok(if progress >= 0.5 { *other } else { *self }),
                }
            },
            _ => Err(()),
        }
    }
}

impl ComputeSquaredDistance for Display {
    #[inline]
    fn compute_squared_distance(&self, other: &Self) -> Result<SquaredDistance, ()> {
        Ok(SquaredDistance::from_sqrt(if *self == *other { 0. } else { 1. }))
    }
}

impl ToAnimatedZero for Display {
    #[inline]
    fn to_animated_zero(&self) -> Result<Self, ()> {
        Err(())
    }
}

/// <https://drafts.csswg.org/css-contain-3/#content-visibility-animation>
#[cfg(feature = "gecko")]
impl Animate for ContentVisibility {
    #[inline]
    fn animate(&self, other: &Self, procedure: Procedure) -> Result<Self, ()> {
        match procedure {
            Procedure::Interpolate { .. } => {
                let (this_weight, other_weight) = procedure.weights();
                match (*self, *other) {
                    (ContentVisibility::Hidden, _) => {
                        Ok(if other_weight > 0.0 { *other } else { *self })
                    },
                    (_, ContentVisibility::Hidden) => {
                        Ok(if this_weight > 0.0 { *self } else { *other })
                    },
                    _ => Err(()),
                }
            },
            _ => Err(()),
        }
    }
}

#[cfg(feature = "gecko")]
impl ComputeSquaredDistance for ContentVisibility {
    #[inline]
    fn compute_squared_distance(&self, other: &Self) -> Result<SquaredDistance, ()> {
        Ok(SquaredDistance::from_sqrt(if *self == *other { 0. } else { 1. }))
    }
}

#[cfg(feature = "gecko")]
impl ToAnimatedZero for ContentVisibility {
    #[inline]
    fn to_animated_zero(&self) -> Result<Self, ()> {
        Err(())
    }
}

/// <https://drafts.csswg.org/css-transitions/#animtype-rect>
impl Animate for ClipRect {
    #[inline]
    fn animate(&self, other: &Self, procedure: Procedure) -> Result<Self, ()> {
        use crate::values::computed::LengthOrAuto;
        let animate_component = |this: &LengthOrAuto, other: &LengthOrAuto| {
            let result = this.animate(other, procedure)?;
            if let Procedure::Interpolate { .. } = procedure {
                return Ok(result);
            }
            if result.is_auto() {
                // FIXME(emilio): Why? A couple SMIL tests fail without this,
                // but it seems extremely fishy.
                return Err(());
            }
            Ok(result)
        };

        Ok(ClipRect {
            top: animate_component(&self.top, &other.top)?,
            right: animate_component(&self.right, &other.right)?,
            bottom: animate_component(&self.bottom, &other.bottom)?,
            left: animate_component(&self.left, &other.left)?,
        })
    }
}

<%
    FILTER_FUNCTIONS = [ 'Blur', 'Brightness', 'Contrast', 'Grayscale',
                         'HueRotate', 'Invert', 'Opacity', 'Saturate',
                         'Sepia' ]
%>

/// <https://drafts.fxtf.org/filters/#animation-of-filters>
impl Animate for AnimatedFilter {
    fn animate(
        &self,
        other: &Self,
        procedure: Procedure,
    ) -> Result<Self, ()> {
        use crate::values::animated::animate_multiplicative_factor;
        match (self, other) {
            % for func in ['Blur', 'DropShadow', 'Grayscale', 'HueRotate', 'Invert', 'Sepia']:
            (Filter::${func}(this), Filter::${func}(other)) => {
                Ok(Filter::${func}(this.animate(other, procedure)?))
            },
            % endfor
            % for func in ['Brightness', 'Contrast', 'Opacity', 'Saturate']:
            (&Filter::${func}(this), &Filter::${func}(other)) => {
                Ok(Filter::${func}(animate_multiplicative_factor(this.0, other.0, procedure)?.into()))
            },
            % endfor
            _ => Err(()),
        }
    }
}

/// <http://dev.w3.org/csswg/css-transforms/#none-transform-animation>
impl ToAnimatedZero for AnimatedFilter {
    fn to_animated_zero(&self) -> Result<Self, ()> {
        match *self {
            % for func in ['Blur', 'DropShadow', 'Grayscale', 'HueRotate', 'Invert', 'Sepia']:
            Filter::${func}(ref this) => Ok(Filter::${func}(this.to_animated_zero()?)),
            % endfor
            % for func in ['Brightness', 'Contrast', 'Opacity', 'Saturate']:
            Filter::${func}(_) => Ok(Filter::${func}(1.0.into())),
            % endfor
            _ => Err(()),
        }
    }
}
