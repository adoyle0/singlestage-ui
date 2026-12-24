use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
#[component]
pub fn MenuShortcutPrimitive(
    children: Children,

    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span
            class=move || {
                format!("singlestage-dropdown-menu-shortcut {}", class.get().unwrap_or_default())
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </span>
    }
}
