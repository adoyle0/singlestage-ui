use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays a badge overlay at the bottom right of an avatar.
#[component]
pub fn AvatarBadge(
    #[prop(optional)] children: Option<Children>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span
            class=move || {
                format!("singlestage-avatar-badge {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children.map(|c| c())}
        </span>
    }
}
