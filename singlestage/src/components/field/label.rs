use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Renders an accessible label associated with controls
#[component]
pub fn FieldLabel(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Whether the element renders as disabled
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Whether the element renders as invalid
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    /// The id of the labeled element if it's not a child
    #[prop(optional, into)]
    label_for: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <LabelPrimitive
            primitive_type=LabelPrimitiveType::FieldLabel
            class
            disabled
            id
            invalid
            label_for

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </LabelPrimitive>
    }
}
