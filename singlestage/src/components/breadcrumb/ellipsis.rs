use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays an ellipsis in place of collapsed breadcrumb items.
#[component]
pub fn BreadcrumbEllipsis() -> impl IntoView {
    view! {
        <span
            aria_current="page"
            aria_hidden="true"
            class=move || {
                format!("singlestage-breadcrumb-ellipsis {}", class.get().unwrap_or_default())
            }
            role="link"

            {..global_attrs_1}
            {..global_attrs_2}
        >

            <svg
                class=""
                style=""
                xmlns="http://www.w3.org/2000/svg"
                width="24"
                height="24"
                viewBox="0 0 24 24"
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-width="2"
                stroke="currentColor"
                fill="none"
            >
                <circle cx="12" cy="12" r="1"></circle>
                <circle cx="19" cy="12" r="1"></circle>
                <circle cx="5" cy="12" r="1"></circle>
            </svg>
            <span class="sr-only">"More"</span>
        </span>
    }
}
