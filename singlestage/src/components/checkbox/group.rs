use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, fieldset)]
/// Contains all the parts of a checkbox group
#[component]
pub fn CheckboxGroup(
    children: Children,

    /// Set or update the invalid state of the checkbox group.
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    /// Reactive signal coupled to the current selected value of the checkbox group.
    #[prop(optional, into)]
    value: Reactive<Vec<String>>,

    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] name: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <CheckboxGroupPrimitive
            primitive_type=CheckboxGroupPrimitiveType::Normal

            class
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
