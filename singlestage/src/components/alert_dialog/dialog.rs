use crate::{Reactive, primitives::*};
use leptos::prelude::*;

/// Contains all the parts of an AlertDialog component.
#[component]
pub fn AlertDialog(
    children: Children,

    /// Set whether or not this popover should be modal meaning it can't be light dismissed
    /// Use this along with the `open` signal for a manually managed popover
    #[prop(optional, into)]
    modal: Reactive<bool>,
    /// Reactive signal that can remotely control the open state of the popover **but is not
    /// coupled to the actual open state of the popover**
    #[prop(optional, into)]
    open: Reactive<bool>,
) -> impl IntoView {
    view! {
        <DialogPrimitive modal open>
            {children()}
        </DialogPrimitive>
    }
}
