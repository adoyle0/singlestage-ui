use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays next to the item content and indicates keyboard shortcuts.
#[component]
pub fn DropdownMenuShortcut(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <MenuShortcutPrimitive
            class

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </MenuShortcutPrimitive>
    }
}
