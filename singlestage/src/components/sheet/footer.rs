use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A component that renders at the bottom of the sheet and typically contains calls to action.
#[component]
pub fn SheetFooter(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <footer
            class=move || {
                format!("singlestage-sheet-footer {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </footer>
    }
}
