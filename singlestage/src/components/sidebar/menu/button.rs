#[cfg(feature = "tooltip")]
use crate::{Tooltip, TooltipContent, TooltipTrigger};

use crate::{SidebarContext, primitives::*};
use leptos::{context::Provider, prelude::*};
use web_sys::MouseEvent;

#[derive(Clone)]
pub(crate) struct SidebarMenuButtonContext {}

/// Wraps content displayed in the click area of a SidebarMenuItem.
#[component]
pub fn SidebarMenuButton(
    children: Children,
    #[prop(optional, into)] tooltip: MaybeProp<String>,
) -> impl IntoView {
    let context = SidebarMenuButtonContext {};
    let sidebar = expect_context::<SidebarContext>();

    #[cfg(feature = "tooltip")]
    if tooltip.get_untracked().is_some() {
        return view! {
            <Provider value=context>
                <Tooltip>
                    <TooltipTrigger>{children()}</TooltipTrigger>
                    <TooltipContent
                        style:display=move || match sidebar.open.get() {
                            true => Some("none"),
                            false => None,
                        }
                        align="center"
                        side=sidebar.side
                    >
                        <p>{tooltip}</p>
                    </TooltipContent>
                </Tooltip>
            </Provider>
        }
        .into_any();
    }

    return view! { <Provider value=context>{children()}</Provider> }.into_any();
}
