use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains a dropdown menu item.
#[component]
pub fn DropdownMenuItem(
    children: Children,

    /// This component will render without styling
    #[prop(optional, into)]
    as_child: MaybeProp<bool>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Controls whether the item appears disabled and is clickable.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// Toggle whether clicking this item dismisses its parent menu
    #[prop(optional, into, default = Reactive::from(true))]
    dismiss: Reactive<bool>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Set whether or not this element should display inset from its normal position.
    #[prop(optional, into)]
    inset: MaybeProp<bool>,
    /// Set the display variant of the item.
    ///
    /// Accepted values: "destructive"
    #[prop(optional, into)]
    variant: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <MenuItemPrimitive
            primitive_type=MenuItemPrimitiveType::Item

            as_child
            class
            disabled
            dismiss
            id
            inset
            variant

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </MenuItemPrimitive>
    }
}
