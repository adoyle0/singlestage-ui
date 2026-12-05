use crate::primitives::*;
use leptos::{context::Provider, prelude::*};

/// Wraps a Button that the user presses to acknowledge the dialog.
#[component]
pub fn AlertDialogAction(children: Children) -> impl IntoView {
    view! {
        <Provider value=TriggerContext {
            trigger_type: TriggerType::Close,
            ..Default::default()
        }>{children()}</Provider>
    }
}
