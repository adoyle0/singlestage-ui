use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A sticky header displayed at the top of the sidebar.
#[component]
pub fn SidebarHeader(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <header
            class=format!("singlestage-sidebar-header {}", class.get().unwrap_or_default())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </header>
    }
}
