use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, checkbox)]
/// A control that allows the user to toggle
/// between checked and not checked.
#[component]
pub fn Checkbox(
    #[prop(optional)] children: Option<Children>,

    /// Reactive signal coupled to the checkbox's invalid state.
    #[prop(optional, into)]
    invalid: Reactive<bool>,

    // LEPTOS ATTRIBUTES
    /// A reactive reference to a DOM node that can be used with the node_ref attribute.
    #[prop(optional, into)]
    node_ref: MaybeProp<NodeRef<leptos::html::Input>>,

    /// Apply classes to the element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set the id of this element.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    #[prop(optional, into)] checked: Reactive<bool>,
    #[prop(optional, into)] disabled: Reactive<bool>,
    #[prop(optional, into)] required: Reactive<bool>,
) -> impl IntoView {
    if let Some(children) = children {
        view! {
            <CheckboxPrimitive
                primitive_type=CheckboxPrimitiveType::Checkbox

                checked
                class
                disabled
                id
                invalid
                node_ref
                required

                {..checkbox_attrs}
                {..global_attrs_1}
                {..global_attrs_2}
            >
                {children()}
            </CheckboxPrimitive>
        }
        .into_any()
    } else {
        view! {
            <CheckboxPrimitive
                primitive_type=CheckboxPrimitiveType::Checkbox

                checked
                class
                disabled
                id
                invalid
                node_ref
                required

                {..checkbox_attrs}
                {..global_attrs_1}
                {..global_attrs_2}
            />
        }
        .into_any()
    }
}
