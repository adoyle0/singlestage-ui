use crate::{Reactive, primitives::*};
use leptos::{context::Provider, prelude::*};

#[component]
pub fn DialogPrimitive(
    children: Children,

    #[prop(into)] modal: Reactive<bool>,
    #[prop(into)] open: Reactive<bool>,
) -> impl IntoView {
    let context = PopoverContext {
        modal,
        open,
        ..Default::default()
    };

    view! { <Provider value=context>{children()}</Provider> }
}
