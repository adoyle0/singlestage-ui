use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, li)]
/// An individual breadcrumb link.
#[component]
pub fn BreadcrumbItem(
    children: Children,

    /// Apply classes to the element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <li
            class=move || {
                format!("singlestage-breadcrumb-item {}", class.get().unwrap_or_default())
            }

            {..li_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </li>
    }
}
