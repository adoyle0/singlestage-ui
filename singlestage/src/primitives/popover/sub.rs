use super::MenuSubContext;
use crate::{Reactive, primitives::*};
use leptos::{context::Provider, prelude::*};

#[component]
pub fn MenuSubPrimitive(
    children: Children,

    #[prop(into)] open: Reactive<bool>,
    #[prop(into)] modal: Reactive<bool>,
) -> impl IntoView {
    let context = MenuSubContext {
        open,
        modal,
        ..Default::default()
    };

    view! {
        <div
            on:mouseenter=move |ev| {
                if let Ok(res) = window().match_media("(pointer:fine)") && let Some(mqlist) = res
                    && mqlist.matches() && !modal.get_untracked()
                {
                    open.set(true);
                }
            }
            on:mouseleave=move |ev| {
                if let Ok(res) = window().match_media("(pointer:fine)") && let Some(mqlist) = res
                    && mqlist.matches() && !modal.get_untracked()
                {
                    open.set(false);
                }
            }
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}
