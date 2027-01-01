use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, fieldset)]
/// A checkbox group component for use with Field components.
#[component]
pub fn FieldCheckboxGroup(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Toggle whether or not the input is disabled.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// Set or update the invalid state of the checkbox group.
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    #[prop(optional, into)] name: MaybeProp<String>,
    /// Reactive signal coupled to the current selected value of the checkbox group.
    #[prop(optional, into)]
    value: Reactive<Vec<String>>,
) -> impl IntoView {
    view! {
        <CheckboxGroupPrimitive
            primitive_type=CheckboxGroupPrimitiveType::Field

            class
            disabled
            invalid
            name
            value

            {..fieldset_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </CheckboxGroupPrimitive>
    }
}
