use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A description of sheet content that renders in the sheet header.
#[component]
pub fn SheetDescription(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <p
            class=move || {
                format!("singlestage-sheet-description {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </p>
    }
}
