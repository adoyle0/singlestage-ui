use crate::ItemContext;
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[attrs(global)]
/// A versatile component for displaying content with media, title, description, and actions.
#[component]
pub fn Item(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set the display size of the `Item`.
    ///
    /// Accepted values: "xs" | "sm" | "default"
    #[prop(optional, into)]
    size: MaybeProp<String>,
    /// Set the display variant of the `Item`.
    ///
    /// Accepted values: "outline" | "muted" | "default"
    #[prop(optional, into)]
    variant: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!(
                    "singlestage-item {} {} {}",
                    match variant.get().unwrap_or_default().as_str() {
                        "muted" => "singlestage-item-variant-muted",
                        "outline" => "singlestage-item-variant-outline",
                        _ => "singlestage-item-variant-default",
                    },
                    match size.get().unwrap_or_default().as_str() {
                        "xs" | "extra-small" => "singlestage-item-size-xs",
                        "sm" | "small" => "singlestage-item-size-sm",
                        _ => "singlestage-item-size-default",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=ItemContext {}>{children()}</Provider>
        </div>
    }
}
