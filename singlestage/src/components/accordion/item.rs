use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, details)]
/// Contains all the parts of a collapsible section.
#[component]
pub fn AccordionItem(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <details
            class=move || format!("singlestage-accordion-item {}", class.get().unwrap_or_default())

            {..details_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </details>
    }
}
