use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Use the EmptyTitle component to display the title of the empty state.
#[component]
pub fn EmptyTitle(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || { format!("singlestage-empty-title {}", class.get().unwrap_or_default()) }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
