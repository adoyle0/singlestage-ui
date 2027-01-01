use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A scrollable wrapper displayed in the middle of the sidebar.
#[component]
pub fn SidebarContent(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <section
            class=move || {
                format!(
                    "singlestage-sidebar-content singlestage-scrollbar {}",
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </section>
    }
}
