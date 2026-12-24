use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The title of the card.
#[component]
pub fn CardTitle(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <h2
            class=move || format!("singlestage-card-title {}", class.get().unwrap_or_default())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </h2>
    }
}
