use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A short description/subheading describing dialog content.
#[component]
pub fn AlertDialogDescription(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <DialogDescriptionPrimitive
            class

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </DialogDescriptionPrimitive>
    }
}
