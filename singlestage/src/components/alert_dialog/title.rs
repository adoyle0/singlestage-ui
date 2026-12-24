use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A title describing dialog content.
#[component]
pub fn AlertDialogTitle(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <DialogTitlePrimitive
            class

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </DialogTitlePrimitive>
    }
}
