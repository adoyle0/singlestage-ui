use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the contents of the alert.
#[component]
pub fn Alert(
    children: Children,

    /// Set the variant of the alert.
    ///
    /// Accepted values: "destructive"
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
                    "singlestage-alert {} {}",
                    match variant.get().unwrap_or_default().as_str() {
                        "destructive" => "singlestage-alert-variant-destructive",
                        _ => "singlestage-alert-variant-default",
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
