use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The component that pops out when the context menu is open.
#[component]
pub fn ContextMenuContent(
    children: Children,

    /// Set how to align the popover
    ///
    /// Accepted values: "start" | "center" | "end"
    /// Default is "start"
    #[prop(optional, into)]
    align: MaybeProp<String>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Set which side the popover opens relative to the trigger point
    ///
    /// Accepted values: "top" | "right" | "bottom" | "left"
    /// Default is "bottom"
    #[prop(optional, into)]
    side: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <MenuContentPrimitive
            primitive_type=MenuContentPrimitiveType::Main

            align
            class
            id
            side
            style

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </MenuContentPrimitive>
    }
}
