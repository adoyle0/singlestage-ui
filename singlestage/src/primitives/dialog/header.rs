use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the dialog title and a description to be rendered in the open dialog.
#[component]
pub fn DialogHeaderPrimitive(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let dialog = expect_context::<PopoverContext>();

    view! {
        <hgroup
            class=move || {
                format!(
                    "{} {}",
                    match dialog.modal.get_untracked() {
                        true => "singlestage-alert-dialog-header",
                        false => "singlestage-dialog-header",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </hgroup>
    }
}
