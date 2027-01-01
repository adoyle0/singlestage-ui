use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Creates a styled text element for use in the ButtonGroup.
#[component]
pub fn ButtonGroupText(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!("singlestage-button-group-text {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
