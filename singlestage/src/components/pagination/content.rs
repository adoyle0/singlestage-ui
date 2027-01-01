use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains pagination content
#[component]
pub fn PaginationContent(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <ul
            class=move || {
                format!("singlestage-pagination-content {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </ul>
    }
}
