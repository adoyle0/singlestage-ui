// TODO: fix alignment bug

use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains a media element such as an icon or image to render in the header of the dialog.
#[component]
pub fn AlertDialogMedia(
    children: Children,

    /// Set the style variant of the media element.
    ///
    /// Accepted values: "destructive"
    #[prop(optional, into)]
    variant: MaybeProp<String>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <DialogMediaPrimitive
            class
            variant

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </DialogMediaPrimitive>
    }
}
