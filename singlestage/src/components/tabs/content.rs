use super::TabsContext;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the content associated with each trigger.
#[component]
pub fn TabsContent(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// This tab's trigger value.
    #[prop(into)]
    value: MaybeProp<String>,
) -> impl IntoView {
    let tabs = expect_context::<TabsContext>();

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
        <div
            aria_expanded=move || { if tab_selected() { "true" } else { "false" } }
            aria_labelledby=move || format!("{}-tab", value.get().unwrap_or_default())
            aria_selected=move || { if tab_selected() { "true" } else { "false" } }
            class=move || format!("singlestage-tabs-content {}", class.get().unwrap_or_default())
            hidden=move || !tab_selected()
            id=move || format!("{}-panel", value.get().unwrap_or_default())
            prop:hidden=move || !tab_selected()
            role="tabpanel"
            tabindex="0"

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
