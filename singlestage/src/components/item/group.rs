use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A container that groups related items together with consistent styling.
#[component]
pub fn ItemGroup(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || { format!("singlestage-item-group {}", class.get().unwrap_or_default()) }
            role="list"

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
