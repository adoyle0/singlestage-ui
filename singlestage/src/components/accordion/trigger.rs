use leptos::prelude::*;
use singlestage_macro::attrs;

/// Optional. Used to wrap content such as an icon to replace the default trigger icon.
#[slot]
pub struct AccordionIcon {
    children: ChildrenFn,
}

#[attrs(global)]
/// Toggles the collapsed state of its associated item. Also serves as the header.
#[component]
pub fn AccordionTrigger(
    children: Children,

    /// Optional. Used to wrap content such as an icon to replace the default trigger icon.
    #[prop(optional)]
    accordion_icon: Option<AccordionIcon>,
) -> impl IntoView {
    view! {
        <summary class="singlestage-accordion-trigger">
            <h3 {..global_attrs_1} {..global_attrs_2}>
                {children()}
                {if let Some(accordion_icon) = accordion_icon {
                    (accordion_icon.children)().into_any()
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
                        >
                            <path d="m6 9 6 6 6-6" />
                        </svg>
                    }
                        .into_any()
                }}
            </h3>
        </summary>
    }
}
