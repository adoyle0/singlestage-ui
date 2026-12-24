use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains all the parts of a card.
#[component]
pub fn Card(
    children: Children,

    /// Set the size of the card.
    ///
    /// Accepted values: "sm"
    #[prop(optional, into)]
    size: MaybeProp<String>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!(
                    "singlestage-card{} {}",
                    match size.get().unwrap_or_default().as_str() {
                        "sm" | "small" => " singlestage-card-size-sm",
                        _ => "",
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
