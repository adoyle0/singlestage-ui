use crate::{ContextMenuContext, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Defines the area where the context menu can be triggered.
#[component]
pub fn ContextMenuTrigger(children: Children) -> impl IntoView {
    let context_menu = expect_context::<ContextMenuContext>();
    let menu = expect_context::<PopoverContext>();

    view! {
        <div
            on:contextmenu=move |ev| {
                ev.prevent_default();
                context_menu.x.set(ev.x());
                context_menu.y.set(ev.y());
                menu.open.set(true);
            }
            on:click=move |_ev| {
                menu.open.set(false);
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
