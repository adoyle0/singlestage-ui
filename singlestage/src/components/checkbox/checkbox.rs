use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, checkbox)]
/// A control that allows the user to toggle
/// between checked and not checked.
#[component]
pub fn Checkbox(
    #[prop(optional)] children: Option<Children>,

    /// Reactive signal coupled to the checkbox's checked value.
    #[prop(optional, into)]
    checked: Reactive<bool>,
    /// Apply classes to the element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Whether the form control is disabled
    #[prop(optional, into)]
    mut disabled: Reactive<bool>,
    /// Associate this element with a form element that may not be its parent by its `id`.
    #[prop(optional, into)]
    form: MaybeProp<String>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Whether the input is invalid
    #[prop(optional, into)]
    mut invalid: Reactive<bool>,
    /// Name of this element. Submitted with the form as part of a name/value pair.
    #[prop(optional, into)]
    name: MaybeProp<String>,
    /// A reactive reference to a DOM node that can be used with the node_ref attribute.
    #[prop(optional, into)]
    node_ref: MaybeProp<NodeRef<leptos::html::Input>>,
    /// Toggle whether or not the user can modify the value of this element.
    #[prop(optional, into)]
    readonly: MaybeProp<bool>,
    /// Toggle whether or not this element requires a value for form submission.
    #[allow(unused)]
    #[prop(optional, into)]
    mut required: Reactive<bool>,
    /// Set the size to render the Switch
    #[allow(unused)]
    #[prop(optional, into)]
    size: MaybeProp<String>,
    /// The value of the control. When specified in the HTML, corresponds to the initial value
    #[prop(optional, into)]
    value: MaybeProp<String>,
) -> impl IntoView {
    if let Some(children) = children {
        view! {
            <CheckboxPrimitive
                primitive_type=CheckboxPrimitiveType::Checkbox

                checked
                class
                disabled
                form
                id
                invalid
                name
                node_ref
                readonly
                required
                size
                value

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
                form
                id
                invalid
                name
                node_ref
                readonly
                required
                size
                value

                {..checkbox_attrs}
                {..global_attrs_1}
                {..global_attrs_2}
            />
        }
        .into_any()
    }
}
