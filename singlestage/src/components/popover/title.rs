use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the title of the popover.
#[component]
pub fn PopoverTitle(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <h1
            class=move || {
                format!("singlestage-popover-title {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </h1>
    }
}
