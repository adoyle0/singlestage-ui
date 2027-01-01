use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the Buttons that make up the ButtonGroup.
#[component]
pub fn ButtonGroup(
    children: Children,

    /// Sets the display direction of the ButtonGroup.
    #[prop(optional, into)]
    orientation: MaybeProp<String>,

    // ARIA ATTRIBUTES
    //
    /// Provide a custom accessible name for this element.
    #[prop(optional, into)]
    aria_label: MaybeProp<String>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            aria_label=move || aria_label.get()
            role="group"
            class=move || {
                format!(
                    "singlestage-button-group {} {}",
                    match orientation.get().unwrap_or_default().as_str() {
                        "vertical" => "singlestage-button-group-orientation-vertical",
                        _ => "singlestage-button-group-orientation-horizontal",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
