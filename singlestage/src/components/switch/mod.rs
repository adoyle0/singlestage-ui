use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, checkbox)]
/// A control that allows the user to toggle between checked and not checked.
#[component]
pub fn Switch(
    #[prop(optional)] children: Option<Children>,

    /// Reactive signal coupled to the checkbox's checked value.
    #[prop(optional, into)]
    checked: Reactive<bool>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Whether the form control is disabled
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Set whether to render the Switch as invalid.
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    /// A reactive reference to a DOM node that can be used with the node_ref attribute.
    #[prop(optional, into)]
    node_ref: MaybeProp<NodeRef<leptos::html::Input>>,
    /// Toggle whether or not this element requires a value for form submission.
    #[prop(optional, into)]
    required: Reactive<bool>,
    /// Set the size to render the Switch.
    ///
    /// Accepted values: "default" (default) | "small"
    #[prop(optional, into)]
    size: MaybeProp<String>,
) -> impl IntoView {
    if let Some(children) = children {
        view! {
            <CheckboxPrimitive
                primitive_type=CheckboxPrimitiveType::Switch

                checked
                class
                disabled
                id
                invalid
                node_ref
                required
                size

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
                primitive_type=CheckboxPrimitiveType::Switch

                checked
                class
                disabled
                id
                invalid
                node_ref
                required
                size

                {..checkbox_attrs}
                {..global_attrs_1}
                {..global_attrs_2}
            />
        }
        .into_any()
    }
}
