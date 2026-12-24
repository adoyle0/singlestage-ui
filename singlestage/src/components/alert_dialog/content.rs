use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains content to be rendered in the main body of the dialog.
#[component]
pub fn AlertDialogContent(
    children: Children,

    /// Toggles whether or not a close button should appear in the top right corner of the dialog.
    #[prop(optional, into)]
    close_button: MaybeProp<bool>,
    /// Set the size of dialog to render.
    ///
    /// Accepted values are "sm"
    #[prop(optional, into)]
    size: MaybeProp<String>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <DialogContentPrimitive
            alert=true
            class
            close_button
            size

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </DialogContentPrimitive>
    }
}
