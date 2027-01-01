use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The component that pops out when the sub trigger is triggered.
#[component]
pub fn ContextMenuSubContent(
    children: Children,

    /// Set how to align the popover
    ///
    /// Accepted values: "start" | "center" | "end"
    /// Default is "start"
    #[prop(optional, into)]
    align: MaybeProp<String>,
    /// Set which side the popover opens relative to the trigger
    ///
    /// Accepted values: "top" | "right" | "bottom" | "left"
    /// Default is "bottom"
    #[prop(optional, into)]
    side: MaybeProp<String>,
    /// Apply classes to the element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set the id of this element.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Define CSS to be applied to the element.
    #[prop(optional, into)]
    style: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <MenuContentPrimitive
            primitive_type=MenuContentPrimitiveType::Sub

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
