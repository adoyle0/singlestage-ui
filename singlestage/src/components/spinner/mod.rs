use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// An indicator that can be used to show a loading state.
#[component]
pub fn Spinner(
    #[prop(optional)] children: Option<Children>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    if let Some(children) = children {
        // Use as_child here?
        view! {
            <span
                aria-label="Loading"
                class=move || {
                    format!("singlestage-spinner-custom {}", class.get().unwrap_or_default())
                }
                role="status"

                {..global_attrs_1}
                {..global_attrs_2}
            >
                {children()}
            </span>
        }
        .into_any()
    } else {
        view! {
            <svg
                aria-label="Loading"
                class=move || format!("singlestage-spinner {}", class.get().unwrap_or_default())
                height="24"
                role="status"
                viewBox="0 0 24 24"
                width="24"
                xmlns="http://www.w3.org/2000/svg"

                {..global_attrs_1}
                {..global_attrs_2}
            >
                <path
                    d="M21 12a9 9 0 1 1-6.219-8.56"
                    fill="none"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    stroke="currentColor"
                />
            </svg>
        }
        .into_any()
    }
}
