use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Layout wrapper that stacks Field components and enables queries for responsive orientations.
#[component]
pub fn FieldGroup(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || { format!("singlestage-field-group {}", class.get().unwrap_or_default()) }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
