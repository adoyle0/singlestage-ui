use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Labels groups of menu items.
#[component]
pub fn DropdownMenuLabel(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Renders the label with disabled styling.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Set whether or not this element should display inset from its normal position.
    #[prop(optional, into)]
    inset: MaybeProp<bool>,
    /// Renders the label with invalid styling.
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    /// Use this to explicitly set the id of the labeled element.
    #[prop(optional, into)]
    label_for: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <LabelPrimitive
            primitive_type=LabelPrimitiveType::MenuLabel
            class
            disabled
            id
            inset
            invalid
            label_for

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </LabelPrimitive>
    }
}
