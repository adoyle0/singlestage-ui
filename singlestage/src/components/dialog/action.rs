use crate::primitives::*;
use leptos::{context::Provider, prelude::*};

/// A context provider that wraps a Button that the user presses to acknowledge the dialog.
#[component]
pub fn DialogAction(children: Children) -> impl IntoView {
    view! {
        <Provider value=TriggerContext {
            trigger_type: TriggerType::Close,
            ..Default::default()
        }>{children()}</Provider>
    }
}
