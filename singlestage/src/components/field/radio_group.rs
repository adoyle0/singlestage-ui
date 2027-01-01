use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, fieldset)]
/// A radio group component for use with Field components.
#[component]
pub fn FieldRadioGroup(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set or update the default value.
    #[prop(optional, into)]
    default: MaybeProp<String>,
    /// Toggle whether or not the input is disabled.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// Set or update the invalid state of the radio group.
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    #[prop(optional, into)] name: MaybeProp<String>,
    /// Reactive signal coupled to the current selected value of the radio group.
    #[prop(optional, into)]
    value: Reactive<String>,
) -> impl IntoView {
    view! {
        <RadioGroupPrimitive
            primitive_type=RadioGroupPrimitiveType::Field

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
