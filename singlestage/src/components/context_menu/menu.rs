use crate::{Reactive, primitives::*};
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[derive(Clone, Default)]
pub(crate) struct ContextMenuContext {
    pub x: RwSignal<i32>,
    pub y: RwSignal<i32>,
}

#[attrs(global)]
/// Contains all the parts of a context menu.
#[component]
pub fn ContextMenu(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let popover_context = PopoverContext {
        modal: Reactive::from(false),
        ..Default::default()
    };
    let menu_context = ContextMenuContext {
        ..Default::default()
    };

    view! {
        <div
            class=move || format!("singlestage-context-menu {}", class.get().unwrap_or_default())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=menu_context>
                <Provider value=popover_context>{children()}</Provider>
            </Provider>
        </div>
    }
}
