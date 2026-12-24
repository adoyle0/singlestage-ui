use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A styled wrapper for displaying text and icons in an InputGroup.
#[component]
pub fn InputGroupText(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span
            class=move || {
                format!("singlestage-input-group-text {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </span>
    }
}
