use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays at the bottom of the dialog, contains calls to action.
#[component]
pub fn DialogFooterPrimitive(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let dialog = expect_context::<PopoverContext>();
    view! {
        <footer
            class=move || {
                format!(
                    "{} {}",
                    match dialog.modal.get_untracked() {
                        true => " singlestage-alert-dialog-footer",
                        false => "singlestage-dialog-footer",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </footer>
    }
}
