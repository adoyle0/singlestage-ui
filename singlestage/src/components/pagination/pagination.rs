use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Pagination with page navigation, next, and previous links.
#[component]
pub fn Pagination(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <nav
            aria_label="pagination"
            role="navigation"
            class=move || format!("singlestage-pagination {}", class.get().unwrap_or_default())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </nav>
    }
}
