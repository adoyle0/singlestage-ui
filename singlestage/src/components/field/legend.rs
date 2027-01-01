use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Legend element for a FieldSet. Use the label variant to align with label sizing.
#[component]
pub fn FieldLegend(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set the display style of the `FieldLegend`.
    ///
    /// Accepted values: "label" | "legend" (default)
    #[prop(optional, into)]
    variant: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <legend
            class=move || {
                format!(
                    "singlestage-field-legend {} {}",
                    match variant.get().unwrap_or_default().as_str() {
                        "label" => "singlestage-field-legend-variant-label",
                        _ => "singlestage-field-legend-variant-legend",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </legend>
    }
}
