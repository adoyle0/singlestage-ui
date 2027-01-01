use crate::{InputGroupContext, Reactive};
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[attrs(global)]
/// The main component that wraps inputs and addons.
#[component]
pub fn InputGroup(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `disabled` attribute indicates whether the element is disabled.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
) -> impl IntoView {
    let context = InputGroupContext {};

    view! {
        <div
            aria_disabled=move || { if disabled.get() { Some("true".to_string()) } else { None } }
            class=move || { format!("singlestage-input-group {}", class.get().unwrap_or_default()) }
            role="group"

            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}
