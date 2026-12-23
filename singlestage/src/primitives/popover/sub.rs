use super::MenuSubContext;
use crate::{Reactive, primitives::*};
use leptos::{context::Provider, prelude::*};

/// Contains all the parts of a sub menu.
#[component]
pub fn MenuSubPrimitive(
    children: Children,

    /// Reactive signal that can remotely control the open state of the popover **but is not
    /// coupled to the actual open state of the popover**
    #[prop(optional, into)]
    open: Reactive<bool>,
    /// Set whether or not this popover should be modal meaning it can't be light dismissed
    /// Use this along with the `open` signal for a manually managed popover
    #[prop(optional, into)]
    modal: Reactive<bool>,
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
