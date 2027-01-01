use crate::primitives::*;
use leptos::{context::Provider, prelude::*};

/// A context provider that wraps Button that the user presses to dismiss the dialog.
#[component]
pub fn DialogCancel(children: Children) -> impl IntoView {
    view! {
        <Provider value=TriggerContext {
            trigger_type: TriggerType::DialogCancel,
            ..Default::default()
        }>{children()}</Provider>
    }
}
