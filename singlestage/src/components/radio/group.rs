use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, fieldset)]
/// Contains all the parts of a radio group
#[component]
pub fn RadioGroup(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set or update the default value for the RadioGroup.
    #[prop(optional, into)]
    default: MaybeProp<String>,
    /// The `disabled` attribute indicates whether the element is disabled.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// A reactive signal that toggles whether all the children Radios appear invalid or not.
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    #[prop(optional, into)] name: MaybeProp<String>,
    /// A reactive value coupled to the currently selected Radio's value.
    #[prop(optional, into)]
    value: Reactive<String>,
) -> impl IntoView {
    view! {
        <RadioGroupPrimitive
            primitive_type=RadioGroupPrimitiveType::Normal

            class
            default
            disabled
            invalid
            name
            value

            {..fieldset_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </RadioGroupPrimitive>
    }
}
