use crate::sidebar::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The label displayed above the group.
#[component]
pub fn SidebarGroupLabel(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let group = expect_context::<SidebarGroupContext>();

    let uuid = uuid::Uuid::new_v4();
    group.label_id.set(uuid.to_string());

    view! {
        <h3
            class=move || {
                format!("singlestage-sidebar-group-label {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
            id=uuid.to_string()
        >
            {children()}
        </h3>
    }
}
