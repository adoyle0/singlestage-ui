use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Use the EmptyContent component to display the content of the empty state such as a button, input or a link.
#[component]
pub fn EmptyContent(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!("singlestage-empty-content {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
