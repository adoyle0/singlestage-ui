use crate::{Reactive, primitives::*};
use leptos::{context::Provider, prelude::*};

/// Extends the Dialog component to display content that complements the main content of the screen.
#[component]
pub fn Sheet(
    children: Children,
    /// Set whether or not this popover should be modal meaning it can't be light dismissed
    /// Use this along with the `open` signal for a manually managed popover
    #[prop(optional, into)]
    modal: Reactive<bool>,
    #[prop(optional, into)] open: Reactive<bool>,
) -> impl IntoView {
    let context = PopoverContext {
        modal,
        open,
        ..Default::default()
    };

    view! { <Provider value=context>{children()}</Provider> }
}
