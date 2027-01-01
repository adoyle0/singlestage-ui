use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The EmptyHeader component wraps the empty media, title, and description.
#[component]
pub fn EmptyHeader(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!("singlestage-empty-header {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
