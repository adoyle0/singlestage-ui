use leptos::{context::Provider, prelude::*};

#[allow(unused)]
#[derive(Clone, Default, PartialEq)]
pub(crate) enum TriggerType {
    #[default]
    Close,
    Collapsible,
    Dialog,
    DialogCancel,
    Menu,
    Popover,
    Sidebar,
}

#[derive(Clone, Default)]
pub(crate) struct TriggerContext {
    pub trigger_type: TriggerType,
}

#[component]
pub fn TriggerPrimitive(children: Children, trigger_type: TriggerType) -> impl IntoView {
    view! { <Provider value=TriggerContext { trigger_type }>{children()}</Provider> }.into_any()
}
