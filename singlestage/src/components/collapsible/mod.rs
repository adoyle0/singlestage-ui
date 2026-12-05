mod content;
pub use content::*;

#[cfg(feature = "button")]
mod trigger;
#[cfg(feature = "button")]
pub use trigger::*;

use crate::{Reactive, primitives::*};
use leptos::{context::Provider, prelude::*};

#[derive(Clone)]
pub(crate) struct CollapsibleContext {
    pub open: Reactive<bool>,
}

/// An interactive component which expands/collapses a panel.
#[component]
pub fn Collapsible(
    children: Children,

    /// Set whether the Item is open (`true`) or closed (`false`). Defaults to `false`
    #[prop(optional, into)]
    open: Reactive<bool>,
) -> impl IntoView {
    let context = CollapsibleContext { open };

    view! { <Provider value=context>{children()}</Provider> }
}
