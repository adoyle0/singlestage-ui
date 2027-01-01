use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Renders content like a button or a badge in the top-right of the header.
#[component]
pub fn CardAction(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || format!("singlestage-card-action {}", class.get().unwrap_or_default())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
