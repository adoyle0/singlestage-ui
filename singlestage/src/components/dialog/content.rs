use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains content to be rendered in the main body of the dialog.
#[component]
pub fn DialogContent(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Toggles whether or not a close button should appear in the top right corner of the dialog.
    ///
    /// Defaults to `true` for `Dialog` and `false` for `AlertDialog`
    #[prop(optional, into)]
    close_button: MaybeProp<bool>,
    /// Set the id of this element.
    #[prop(optional, into)]
    id: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <DialogContentPrimitive
            alert=false
            class
            close_button
            id

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </DialogContentPrimitive>
    }
}
