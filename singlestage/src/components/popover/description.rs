use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays a description of popover content.
#[component]
pub fn PopoverDescription(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <p
            class=move || {
                format!("singlestage-popover-description {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </p>
    }
}
