use crate::Button;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
#[component]
pub fn SidebarMenuAction(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    #[prop(optional, into)] show_on_hover: MaybeProp<bool>,
) -> impl IntoView {
    view! {
        <Button
            as_child=true
            class=format!(
                "singlestage-sidebar-menu-action{} {}",
                match show_on_hover.get_untracked().unwrap_or_default() {
                    false => "",
                    true => " singlestage-sidebar-menu-action-show-on-hover",
                },
                class.get().unwrap_or_default(),
            )

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </Button>
    }
}
