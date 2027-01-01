// TODO: Merge with Separator primitive

use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Visually separates sidebar content.
#[component]
pub fn SidebarSeparator(
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <hr
            class=move || {
                format!("singlestage-sidebar-separator {}", class.get().unwrap_or_default())
            }
            role="separator"

            {..global_attrs_1}
            {..global_attrs_2}
        />
    }
}
