use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Renders a group of `Avatar` components.
#[component]
pub fn AvatarGroup(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!("singlestage-avatar-group {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
