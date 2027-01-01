use crate::Reactive;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains arbitrary badge content.
#[component]
pub fn Badge(
    children: Children,

    /// Toggle whether or not this badge appears invalid.
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    /// Define the badge variant. Defaults to `"primary"`.
    /// Accepted values: "primary" | "secondary" | "destructive" | "outline"
    #[prop(optional, into)]
    variant: MaybeProp<String>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span
            aria_invalid=move || if invalid.get() { Some("true") } else { None }
            class=move || {
                format!(
                    "singlestage-badge {} {}",
                    match variant.get().unwrap_or_default().as_str() {
                        "secondary" => "singlestage-badge-variant-secondary",
                        "destructive" => "singlestage-badge-variant-destructive",
                        "outline" => "singlestage-badge-variant-outline",
                        "ghost" => "singlestage-badge-variant-ghost",
                        "link" => "singlestage-badge-variant-link",
                        _ => "singlestage-badge-variant-default",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </span>
    }
}
