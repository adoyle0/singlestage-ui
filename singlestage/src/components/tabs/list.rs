use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the triggers that are aligned along the edge of the active content.
#[component]
pub fn TabsList(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set the display variant of the tab buttons.
    ///
    /// Accepted values: "default" (default) | "line"
    #[prop(optional, into)]
    variant: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <nav
            class=move || {
                format!(
                    "singlestage-tabs-list {} {}",
                    match variant.get().unwrap_or_default().as_str() {
                        "line" => "singlestage-tabs-list-variant-line",
                        _ => "singlestage-tabs-list-variant-default",
                    },
                    class.get().unwrap_or_default(),
                )
            }
            role="tablist"

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </nav>
    }
}
