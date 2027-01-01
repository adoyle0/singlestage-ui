use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
#[component]
pub fn DialogMediaPrimitive(
    children: Children,

    #[prop(into)] class: MaybeProp<String>,
    #[prop(into)] variant: MaybeProp<String>,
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
