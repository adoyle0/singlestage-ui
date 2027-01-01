use super::AvatarContext;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, img)]
/// Renders an image inside the avatar.
#[component]
pub fn AvatarImage(
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let avatar = expect_context::<AvatarContext>();
    let img_ref = NodeRef::<leptos::html::Img>::new();

    // Check loaded state on wasm load
    Effect::new(move || {
        if let Some(img) = img_ref.get() {
            avatar.img_loaded.set(img.complete());
        }
    });

    view! {
        <img
            class=move || {
                format!("singlestage-avatar-image {}", class.get().unwrap_or_default())
            }
            node_ref=img_ref
            on:load=move |_| avatar.img_loaded.set(true)
            style:display=move || {
                match avatar.img_loaded.get() {
                    true => "block",
                    false => "none",
                }
                    .to_string()
            }

            {..img_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        />
    }
}
