use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The component that pops out when the popover is open.
#[component]
pub fn PopoverContent(
    children: Children,

    /// Set how to align the popover
    ///
    /// Accepted values: "start" | "center" | "end"
    /// Default is "start"
    #[prop(optional, into)]
    align: MaybeProp<String>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Set which side the popover opens relative to the trigger
    ///
    /// Accepted values: "top" | "right" | "bottom" | "left"
    /// Default is "bottom"
    #[prop(optional, into)]
    side: MaybeProp<String>,
) -> impl IntoView {
    let menu = expect_context::<PopoverContext>();
    let menu_ref = NodeRef::<leptos::html::Menu>::new();

    Effect::new(move || {
        if let Some(popover) = menu_ref.get() {
            let _ = popover.toggle_popover_with_force(menu.open.get());
        }
    });

    view! {
        <menu
            class=move || {
                format!(
                    "singlestage-popover-content singlestage-popover singlestage-popover-animations {} {} {}",
                    match side.get().unwrap_or_default().as_str() {
                        "top" => "singlestage-popover-top",
                        "right" => "singlestage-popover-right",
                        "left" => "singlestage-popover-left",
                        _ => "singlestage-popover-bottom",
                    },
                    match align.get().unwrap_or_default().as_str() {
                        "center" => "singlestage-popover-center",
                        "end" => "singlestage-popover-end",
                        _ => "singlestage-popover-start",
                    },
                    class.get().unwrap_or_default(),
                )
            }
            node_ref=menu_ref
            id={
                let menu_id = id.get().unwrap_or(uuid::Uuid::new_v4().to_string());
                menu.target_id.set(menu_id.clone());
                menu_id
            }
            popover=move || if !menu.modal.get() { "auto" } else { "manual" }
            style:position-anchor=move || { format!("--{}", menu.trigger_id.get()) }
            role="menu"

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </menu>
    }
}
