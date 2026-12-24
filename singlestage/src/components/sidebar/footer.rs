use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A sticky footer displayed at the bottom of the sidebar.
#[component]
pub fn SidebarFooter(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <footer
            class=move || format!("singlestage-sidebar-footer {}", class.get().unwrap_or_default())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </footer>
    }
}
