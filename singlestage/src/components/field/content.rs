use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Flex column that groups control and descriptions when the label sits beside the control. Not
/// required if you have no description.
#[component]
pub fn FieldContent(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!("singlestage-field-content {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
