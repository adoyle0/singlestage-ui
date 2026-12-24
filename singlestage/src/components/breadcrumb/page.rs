use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays the current page in the breadcrumb (non-clickable).
#[component]
pub fn BreadcrumbPage(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span
            aria_current="page"
            aria_disabled="true"
            class=move || {
                format!("singlestage-breadcrumb-page {}", class.get().unwrap_or_default())
            }
            role="link"

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </span>
    }
}
