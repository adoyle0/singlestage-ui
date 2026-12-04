use crate::{Reactive, primitives::*};
use leptos::{context::Provider, prelude::*};

/// Displays rich content in a portal, triggered by a button.
#[component]
pub fn Popover(
    children: Children,

    /// Set whether or not this popover should be modal, meaning it can't be light dismissed
    /// Use this along with the `open` signal for a manually managed popover
    #[prop(optional, into, default = Reactive::from(false))]
    modal: Reactive<bool>,
    /// Reactive signal that can remotely control the open state of the popover **but is not
    /// coupled to the actual open state of the popover** unless `modal` is set to `true`
    #[prop(optional, into)]
    open: Reactive<bool>,
) -> impl IntoView {
    let context = PopoverContext {
        modal,
        open,
        ..Default::default()
    };

    view! { <Provider value=context>{children()}</Provider> }
}
