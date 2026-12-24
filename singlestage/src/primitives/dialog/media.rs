use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains a media element such as an icon or image to render in the header of the dialog.
#[component]
pub fn DialogMediaPrimitive(
    children: Children,

    /// The display variant of the media element such as "destructive".
    #[prop(optional, into)]
    variant: MaybeProp<String>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!(
                    "singlestage-alert-dialog-media{} {}",
                    match variant.get().unwrap_or_default().as_str() {
                        "destructive" => " singlestage-alert-dialog-media-variant-destructive",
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
