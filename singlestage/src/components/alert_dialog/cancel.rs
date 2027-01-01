use crate::primitives::*;
use leptos::{context::Provider, prelude::*};

/// Wraps Button that the user presses to dismiss the dialog.
#[component]
pub fn AlertDialogCancel(children: Children) -> impl IntoView {
    view! {
        <Provider value=TriggerContext {
            trigger_type: TriggerType::DialogCancel,
            ..Default::default()
        }>{children()}</Provider>
    }
}
