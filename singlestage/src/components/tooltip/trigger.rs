use crate::{TooltipContext, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Wraps the triggering element and opens the tooltip when hovered.
#[component]
pub fn TooltipTrigger(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let tooltip = expect_context::<TooltipContext>();

    let trigger_id = id.get().unwrap_or(uuid::Uuid::new_v4().to_string());
    tooltip.trigger_id.set(trigger_id.clone());

    view! {
        <div
            class=move || format!("singlestage-tooltip {}", class.get().unwrap_or_default())
            style:anchor-name=format!("--{}", &trigger_id)
            id=trigger_id
            on:mouseenter=move |_| {
                if let Ok(res) = window().match_media("(pointer:fine)") && let Some(mqlist) = res
                    && mqlist.matches()
                {
                    tooltip.open.set(true);
                }
            }
            on:mouseleave=move |_| {
                if let Ok(res) = window().match_media("(pointer:fine)") && let Some(mqlist) = res
                    && mqlist.matches()
                {
                    tooltip.open.set(false);
                }
            }
            on:focusin=move |_| {
                if let Ok(res) = window().match_media("(pointer:fine)") && let Some(mqlist) = res
                    && mqlist.matches()
                {
                    tooltip.open.set(true);
                }
            }
            on:focusout=move |_| {
                if let Ok(res) = window().match_media("(pointer:fine)") && let Some(mqlist) = res
                    && mqlist.matches()
                {
                    tooltip.open.set(false);
                }
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
