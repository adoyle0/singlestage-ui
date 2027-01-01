use crate::PaginationLink;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, a)]
/// A pagination next button
#[component]
pub fn PaginationNext(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! {
        <PaginationLink
            aria_label="Go to next page"
            size="default"

            {..a_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            <span class="singlestage-pagination-next-text">
                {if let Some(children) = children {
                    children().into_any()
                } else {
                    "Next".into_any()
                }}
            </span>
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
        </PaginationLink>
    }
}
