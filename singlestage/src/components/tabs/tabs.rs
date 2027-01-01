use super::TabsContext;
use crate::Reactive;
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[attrs(global)]
/// A set of layered sections of content—known as tab panels—that are displayed one at a time.
#[component]
pub fn Tabs(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set which direction the tabs should flow.
    ///
    /// Accepted values: "horizontal" (default) | "vertical"
    #[prop(optional, into)]
    orientation: MaybeProp<String>,
    /// Reactive signal coupled to the value of the current selected tab
    #[prop(optional, into)]
    value: Reactive<String>,
) -> impl IntoView {
    let context = TabsContext { value };

    view! {
        <div
            class=move || {
                format!(
                    "singlestage-tabs {} {}",
                    match orientation.get().unwrap_or_default().as_str() {
                        "vertical" => "singlestage-tabs-orientation-vertical",
                        _ => "singlestage-tabs-orientation-horizontal",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}
