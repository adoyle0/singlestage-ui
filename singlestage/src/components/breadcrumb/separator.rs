use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, li)]
/// Separates breadcrumb items. Can render any children as a custom marker.
#[component]
pub fn BreadcrumbSeparator(
    #[prop(optional)] children: Option<Children>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <li
            aria_hidden="true"
            class=move || {
                format!("singlestage-breadcrumb-separator {}", class.get().unwrap_or_default())
            }
            role="presentation"
            value=move || value.get()

            {..li_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {if let Some(children) = children {
                children()
            } else {
                view! {
                    <svg
                        xmlns="http://www.w3.org/2000/svg"
                        width="24"
                        height="24"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        class="lucide lucide-chevron-right-icon lucide-chevron-right"
                    >
                        <path d="m9 18 6-6-6-6" />
                    </svg>
                }
                    .into_any()
            }}
        </li>
    }
}
