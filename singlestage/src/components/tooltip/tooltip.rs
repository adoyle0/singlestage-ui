use crate::{Reactive, primitives::*};
use leptos::{context::Provider, prelude::*};

/// A popup that displays information related to an element when the element receives keyboard
/// focus or the mouse hovers over it.
#[component]
pub fn Tooltip(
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
