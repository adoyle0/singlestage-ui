#[cfg(feature = "sidebar")]
use crate::SidebarMenuButtonContext;

use crate::{Reactive, TooltipContext, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the content displayed within the tooltip popover.
#[component]
pub fn TooltipContent(
    children: Children,

    /// Set where the tooltip is rendered along the chosen side.
    ///
    /// Accepted values: "center" (default) | "start" | "end".
    #[prop(optional, into)]
    align: MaybeProp<String>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set which side of the triggering element that the tooltip will spawn from.
    ///
    /// Accepted values: "top" (default) | "right" | "bottom" | "left".
    #[prop(optional, into)]
    side: Reactive<String>,
) -> impl IntoView {
    let tooltip = expect_context::<TooltipContext>();
    let content_ref = NodeRef::<leptos::html::Div>::new();

    Effect::new(move || {
        if let Some(content) = content_ref.get() {
            let _ = content.toggle_popover_with_force(tooltip.open.get());
        }
    });

    #[cfg(feature = "sidebar")]
    let in_sidebar_menu_button: bool = use_context::<SidebarMenuButtonContext>().is_some();
    #[cfg(not(feature = "sidebar"))]
    let in_sidebar_menu_button: bool = false;

    view! {
        <div
            class=move || {
                format!(
                    "singlestage-tooltip-content singlestage-popover singlestage-popover-animations {} {} {}",
                    if in_sidebar_menu_button {
                        match side.get().as_str() {
                            "right" => "singlestage-popover-left",
                            _ => "singlestage-popover-right",
                        }
                    } else {
                        match side.get().as_str() {
                            "right" => "singlestage-popover-right",
                            "bottom" => "singlestage-popover-bottom",
                            "left" => "singlestage-popover-left",
                            _ => "singlestage-popover-top",
                        }
                    },
                    match align.get().unwrap_or_default().as_str() {
                        "start" => "singlestage-popover-start",
                        "end" => "singlestage-popover-end",
                        _ => "singlestage-popover-center",
                    },
                    class.get().unwrap_or_default(),
                )
            }
            node_ref=content_ref
            popover="hint"
            style:position-anchor=move || format!("--{}", tooltip.trigger_id.get())
            on:toggle=move |_| {
                if let Some(content) = content_ref.get_untracked() {
                    tooltip.open.set(content.matches(":popover-open").unwrap_or(false));
                }
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
