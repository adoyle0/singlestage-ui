use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The main component of the empty state. Wraps the EmptyHeader and EmptyContent components.
#[component]
pub fn Empty(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || { format!("singlestage-empty {}", class.get().unwrap_or_default()) }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
