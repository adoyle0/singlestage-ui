use crate::{Reactive, primitives::*};
use leptos::prelude::*;

/// Contains all the parts of a sub menu.
#[component]
pub fn DropdownMenuSub(
    children: Children,

    #[prop(optional, into)] modal: Reactive<bool>,
    /// Reactive signal that can remotely control the open state of the popover **but is not
    /// coupled to the actual open state of the popover**
    #[prop(optional, into)]
    open: Reactive<bool>,
) -> impl IntoView {
    view! {
        <MenuSubPrimitive modal open>
            {children()}
        </MenuSubPrimitive>
    }
}
