use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the actionable section of an Item.
#[component]
pub fn ItemActions(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!("singlestage-item-actions {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
