use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, ol)]
/// Displays the ordered list of breadcrumb items.
#[component]
pub fn BreadcrumbList(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <ol
            class=move || {
                format!("singlestage-breadcrumb-list {}", class.get().unwrap_or_default())
            }

            {..ol_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </ol>
    }
}
