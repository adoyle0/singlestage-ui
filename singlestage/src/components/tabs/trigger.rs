use super::TabsContext;
use crate::Reactive;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, button)]
/// The button that activates its associated content.
#[component]
pub fn TabsTrigger(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `disabled` attribute indicates whether the element is disabled.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// The value of the tab that this button triggers.
    #[prop(optional, into)]
    value: MaybeProp<String>,
) -> impl IntoView {
    let tabs = expect_context::<TabsContext>();

    if tabs.value.get_untracked().is_empty() {
        tabs.value.set(value.get_untracked().unwrap_or_default())
    }

    let tab_selected = move || {
        if let Some(value) = value.get()
            && value == tabs.value.get()
        {
            true
        } else {
            false
        }
    };

    view! {
        <button
            aria_controls=move || format!("{}-panel", value.get().unwrap_or_default())
            aria_disabled=move || { if disabled.get() { Some("true") } else { None } }
            aria_selected=move || { if tab_selected() { "true" } else { "false" } }
            class=move || format!("singlestage-tabs-trigger {}", class.get().unwrap_or_default())
            disabled
            prop:disabled=move || disabled.get()
            id=move || format!("{}-tab", value.get().unwrap_or_default())
            on:click=move |_| {
                if let Some(value) = value.get_untracked() {
                    tabs.value.set(value)
                }
            }
            role="tab"
            tabindex=move || { if tab_selected() { "0" } else { "-1" } }
            type="button"

            {..button_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </button>
    }
}
