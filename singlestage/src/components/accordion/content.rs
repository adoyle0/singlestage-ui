use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the collapsible content for an item.
#[component]
pub fn AccordionContent(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <section
            class=move || {
                format!("singlestage-accordion-content {} ", class.get().unwrap_or_default())
            }
            {..global_attrs_1}
            {..global_attrs_2}
        >
            <div class="singlestage-accordion-content-inner">{children()}</div>
        </section>
    }
}
