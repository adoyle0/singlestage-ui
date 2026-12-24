use super::AvatarContext;
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the contents of an avatar.
#[component]
pub fn Avatar(
    children: Children,

    /// Set which size avatar to display.
    ///
    /// Accepted values: "sm" | "default" | "lg"
    /// Default value is "default"
    #[prop(optional, into)]
    size: MaybeProp<String>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let context = AvatarContext {
        img_loaded: RwSignal::new(false),
    };

    view! {
        <span
            class=move || {
                format!(
                    "singlestage-avatar {} {}",
                    match size.get().unwrap_or_default().as_str() {
                        "sm" => "singlestage-avatar-size-sm",
                        "lg" => "singlestage-avatar-size-lg",
                        _ => "singlestage-avatar-size-default",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=context>{children()}</Provider>
        </span>
    }
}
