use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A styled header container for use within PopoverContent.
#[component]
pub fn PopoverHeader(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <hgroup
            class=move || format!("singlestage-popover-header {}", class.get().unwrap_or_default())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </hgroup>
    }
}
