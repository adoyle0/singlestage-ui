use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Wraps the content of a sidebar group.
#[component]
pub fn SidebarGroupContent(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!("singlestage-sidebar-group-content {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
