use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains media content such as an icon or image for an Item.
#[component]
pub fn ItemMedia(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set the display style of the `ItemMedia`.
    ///
    /// Accepted values: "icon" | "image"
    #[prop(optional, into)]
    variant: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!(
                    "singlestage-item-media {} {}",
                    match variant.get().unwrap_or_default().as_str() {
                        "icon" => "singlestage-item-media-variant-icon",
                        "image" => "singlestage-item-media-variant-image",
                        _ => "singlestage-item-media-variant-default",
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
