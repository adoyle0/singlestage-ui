use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A checkbox item for context menus.
#[component]
pub fn ContextMenuCheckboxItem(
    children: Children,

    /// A reactive signal coupled to the checkbox's checked value.
    #[prop(optional, into)]
    checked: Reactive<bool>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `disabled` attribute indicates whether the element is disabled.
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
    /// The value of the control. When specified in the HTML, corresponds to the initial value
    #[prop(optional, into)]
    value: MaybeProp<String>,
    /// Set the display variant of the item.
    ///
    /// Accepted values: "destructive"
    #[prop(optional, into)]
    variant: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <MenuItemPrimitive
            primitive_type=MenuItemPrimitiveType::Checkbox

            as_child=false
            checked
            class
            disabled
            dismiss
            id
            inset
            value
            variant

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </MenuItemPrimitive>
    }
}
