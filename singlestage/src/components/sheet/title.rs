use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A title that quickly describes sheet content.
#[component]
pub fn SheetTitle(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <h2
            class=move || { format!("singlestage-sheet-title {}", class.get().unwrap_or_default()) }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </h2>
    }
}
