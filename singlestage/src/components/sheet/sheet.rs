use crate::{Reactive, primitives::*};
use leptos::{context::Provider, prelude::*};

/// Extends the Dialog component to display content that complements the main content of the screen.
#[component]
pub fn Sheet(
    children: Children,
    #[prop(optional, into)] modal: Reactive<bool>,
    #[prop(optional, into)] open: Reactive<bool>,
) -> impl IntoView {
    let context = PopoverContext {
        modal,
        open,
        ..Default::default()
    };

    view! { <Provider value=context>{children()}</Provider> }
}
