use crate::primitives::*;
use leptos::prelude::*;

#[component]
pub fn AlertDialogTrigger(children: Children) -> impl IntoView {
    view! { <TriggerPrimitive trigger_type=TriggerType::Dialog>{children()}</TriggerPrimitive> }
}
