use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains all the parts of an accordion.
#[component]
pub fn Accordion(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <section
            class=move || { format!("singlestage-accordion {}", class.get().unwrap_or_default()) }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </section>
    }
}
