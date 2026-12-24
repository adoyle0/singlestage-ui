use super::MenuGroupContext;
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains multiple items.
#[component]
pub fn MenuGroupPrimitive(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let heading_id = RwSignal::new("".to_string());

    let context = MenuGroupContext {
        heading_id: heading_id.into(),
        ..Default::default()
    };

    view! {
        <div
            aria_labelledby=move || heading_id.get()
            class=move || {
                format!("singlestage-dropdown-menu-group {}", class.get().unwrap_or_default())
            }
            role="group"

            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}
