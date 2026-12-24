use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays a count representing additional hidden avatars.
#[component]
pub fn AvatarGroupCount(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!("singlestage-avatar-group-count {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
