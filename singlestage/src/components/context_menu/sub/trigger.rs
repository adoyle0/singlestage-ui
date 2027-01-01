use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A context menu item that triggers a sub menu.
#[component]
pub fn ContextMenuSubTrigger(
    children: Children,

    /// This component will render without styling
    #[prop(optional, into)]
    as_child: MaybeProp<bool>,
    /// Controls whether the item appears disabled and is clickable.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// Set whether or not this element should display inset from its normal position.
    #[prop(optional, into)]
    inset: MaybeProp<bool>,
    /// Set the display variant of the item.
    ///
    /// Accepted values: "destructive"
    #[prop(optional, into)]
    variant: MaybeProp<String>,
    /// Apply classes to the element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set the id of this element.
    #[prop(optional, into)]
    id: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <MenuItemPrimitive
            primitive_type=MenuItemPrimitiveType::SubTrigger

            as_child
            class
            disabled
            dismiss=false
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
