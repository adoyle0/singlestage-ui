use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A header group that contains a title and description and renders at the top of the sheet.
#[component]
pub fn SheetHeader(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <hgroup
            class=format!("singlestage-sheet-header {}", class.get().unwrap_or_default())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </hgroup>
    }
}
