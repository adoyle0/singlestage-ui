use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays icons, text, buttons, or other content alongside inputs.
#[component]
pub fn InputGroupAddon(
    children: Children,

    /// Set how child content should be aligned.
    ///
    /// Accepted values: "inline-start" | "inline-end" | "block-start" | "block-end".
    /// Default: "inline-start"
    #[prop(optional, into)]
    align: MaybeProp<String>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!(
                    "singlestage-input-group-addon {} {}",
                    match align.get().unwrap_or_default().as_str() {
                        "inline-end" => "singlestage-input-group-addon-align-inline-end",
                        "block-start" => "singlestage-input-group-addon-align-block-start",
                        "block-end" => "singlestage-input-group-addon-align-block-end",
                        _ => "singlestage-input-group-addon-align-inline-start",
                    },
                    class.get().unwrap_or_default(),
                )
            }
            role="group"

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
