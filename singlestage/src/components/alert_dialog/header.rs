use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the dialog title and a description to be rendered in the open dialog.
#[component]
pub fn AlertDialogHeader(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <DialogHeaderPrimitive
            class

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </DialogHeaderPrimitive>
    }
}
