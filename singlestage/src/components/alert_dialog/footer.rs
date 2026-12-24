use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays at the bottom of the dialog, contains calls to action.
#[component]
pub fn AlertDialogFooter(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <DialogFooterPrimitive
            class

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </DialogFooterPrimitive>
    }
}
