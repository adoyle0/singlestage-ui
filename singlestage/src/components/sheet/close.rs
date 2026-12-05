use crate::primitives::*;
use leptos::{context::Provider, prelude::*};

/// Wraps a button to be used to trigger closing the sheet.
#[component]
pub fn SheetClose(children: Children) -> impl IntoView {
    view! {
        <Provider value=TriggerContext {
            trigger_type: TriggerType::Close,
            ..Default::default()
        }>{children()}</Provider>
    }
}
