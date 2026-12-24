use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Renders at the top of the card. Contains the card title and card description.
#[component]
pub fn CardHeader(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <hgroup
            class=move || format!("singlestage-card-header {}", class.get().unwrap_or_default())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </hgroup>
    }
}
