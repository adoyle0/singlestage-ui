use super::AvatarContext;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Renders a text fallback inside the avatar.
#[component]
pub fn AvatarFallback(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let avatar = expect_context::<AvatarContext>();

    view! {
        <span
            class=move || {
                format!("singlestage-avatar-fallback {}", class.get().unwrap_or_default())
            }
            style:display=move || {
                match avatar.img_loaded.get() {
                    true => "none",
                    false => "flex",
                }
                    .to_string()
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </span>
    }
}
