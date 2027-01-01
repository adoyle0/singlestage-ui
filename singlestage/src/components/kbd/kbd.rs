use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains a single styled input indication.
#[component]
pub fn Kbd(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <kbd
            class=move || { format!("singlestage-kbd {}", class.get().unwrap_or_default()) }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </kbd>
    }
}
