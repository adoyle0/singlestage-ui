use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Use the EmptyMedia component to display the media of the empty state such as an icon or an
/// image. You can also use it to display other components such as an avatar.
#[component]
pub fn EmptyMedia(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Select which variant to render.
    /// Accepted values: "icon".
    #[prop(optional, into)]
    variant: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!(
                    "singlestage-empty-media {} {}",
                    match variant.get().unwrap_or_default().as_str() {
                        "icon" => "singlestage-empty-media-icon",
                        _ => "singlestage-empty-media-default",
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
