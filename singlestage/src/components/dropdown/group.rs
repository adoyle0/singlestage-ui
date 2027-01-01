use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Visually groups multiple menu items.
#[component]
pub fn DropdownMenuGroup(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <MenuGroupPrimitive
            class

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </MenuGroupPrimitive>
    }
}
