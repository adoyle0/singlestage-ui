use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, li)]
/// A menu item within the SidebarMenuSub menu.
#[component]
pub fn SidebarMenuSubItem(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <li
            class=move || {
                format!("singlestage-sidebar-menu-sub-item {}", class.get().unwrap_or_default())
            }

            {..li_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </li>
    }
}
