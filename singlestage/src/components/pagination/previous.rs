use crate::PaginationLink;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, a)]
/// A pagination previous button
#[component]
pub fn PaginationPrevious(
    #[prop(optional)] children: Option<Children>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <PaginationLink
            aria_label="Go to previous page"
            size="default"

            {..a_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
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
                class="lucide lucide-chevron-left-icon lucide-chevron-left"
            >
                <path d="m15 18-6-6 6-6" />
            </svg>
            <span class="singlestage-pagination-previous-text">
                {if let Some(children) = children {
                    children().into_any()
                } else {
                    "Previous".into_any()
                }}
            </span>
        </PaginationLink>
    }
}
