use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, li)]
/// Contains an element within the SidebarMenu.
#[component]
pub fn SidebarMenuItem(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <li
            class=move || {
                format!("singlestage-sidebar-menu-item {}", class.get().unwrap_or_default())
            }

            {..li_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </li>
    }
}
