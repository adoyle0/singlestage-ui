use super::*;
use crate::{Reactive, primitives::*};
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[derive(Clone)]
pub struct SidebarContext {
    pub is_mobile: Reactive<bool>,
    pub modal: Reactive<bool>,
    pub open: Reactive<bool>,
    pub side: Reactive<String>,
}

#[attrs(global)]
/// A Sidebar container that takes in initial state and provides SidebarContext to its children.
#[component]
pub fn SidebarProvider(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Reactive signal coupled to the sidebar's mobile state.
    #[prop(optional, into)]
    is_mobile: Reactive<bool>,
    /// Disables changing to a Sheet on small screens when true
    #[prop(optional, into)]
    modal: Reactive<bool>,
    /// Reactive signal coupled to the sidebar's open state.
    #[prop(optional, into, default = Reactive::from(true))]
    open: Reactive<bool>,
    /// Reactive signal coupled to which side of its container the sidebar renders on.
    #[prop(optional, into, default = Reactive::from("left".to_string()))]
    side: Reactive<String>,
) -> impl IntoView {
    let context = PopoverContext {
        is_mobile,
        modal,
        open,
        side,
        ..Default::default()
    };

    let sidebar_context = SidebarContext {
        is_mobile,
        modal,
        open,
        side,
    };
    provide_context(sidebar_context);

    view! {
        <Provider value=context>
            <div
                class=move || {
                    format!("singlestage-sidebar-wrapper {}", class.get().unwrap_or_default())
                }

                {..global_attrs_1}
                {..global_attrs_2}
            >
                {children()}
            </div>
        </Provider>
    }
}
