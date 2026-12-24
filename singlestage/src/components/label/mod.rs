use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Renders an accessible label associated with controls
#[component]
pub fn Label(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `disabled` attribute indicates whether the element is disabled.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Set whether or not this element should display inset from its normal position.
    /// (For use in popover menus)
    #[prop(optional, into)]
    inset: MaybeProp<bool>,
    /// Whether the element renders as invalid
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    /// The id of the labeled element if it's not a child
    #[prop(optional, into)]
    label_for: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <LabelPrimitive
            primitive_type=LabelPrimitiveType::Label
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
