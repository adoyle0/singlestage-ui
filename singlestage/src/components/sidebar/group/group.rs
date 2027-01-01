use crate::SidebarGroupContext;
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[attrs(global)]
/// Creates a section in the content area of the sidebar that groups similar items.
#[component]
pub fn SidebarGroup(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let label_id = RwSignal::new("".to_string());

    let context = SidebarGroupContext { label_id };
    view! {
        <div
            aria_labelledby=move || label_id.get()
            class=move || format!("singlestage-sidebar-group {}", class.get().unwrap_or_default())
            role="group"

            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}
