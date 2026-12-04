#[cfg(feature = "tooltip")]
use crate::tooltip::*;

use crate::{Button, primitives::*};
use leptos::{context::Provider, prelude::*};

/// A Button wrapper that toggles showing/hiding of the sidebar.
#[component]
pub fn SidebarTrigger(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    let sidebar = expect_context::<PopoverContext>();

    if let Some(children) = children {
        return view! { <TriggerPrimitive trigger_type=TriggerType::Dialog>{children()}</TriggerPrimitive> }.into_any();
    }

    let button = view! {
        <Button
            aria_controls=sidebar.target_id
            command="toggle-popover"
            commandfor=sidebar.target_id
            on:click=move |ev| {
                ev.prevent_default();
                sidebar.open.set(!sidebar.open.get_untracked());
            }
            popovertarget=sidebar.target_id
            size="sm-icon"
            variant="ghost"
        >
            {move || match sidebar.side.get().as_str() {
                "left" => {
                    view! {
                        <svg
                            xmlns="http://www.w3.org/2000/svg"
                            width="24"
                            height="24"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                        >
                            <rect width="18" height="18" x="3" y="3" rx="2" />
                            <path d="M9 3v18" />
                        </svg>
                    }
                        .into_any()
                }
                &_ => {
                    view! {
                        <svg
                            xmlns="http://www.w3.org/2000/svg"
                            width="24"
                            height="24"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                        >
                            <rect width="18" height="18" x="3" y="3" rx="2" />
                            <path d="M15 3v18" />
                        </svg>
                    }
                        .into_any()
                }
            }}
        </Button>
    };

    #[cfg(feature = "tooltip")]
    return view! {
        <Tooltip>
            <TooltipTrigger>{button}</TooltipTrigger>
            <TooltipContent side="bottom">
                <p>"Toggle Sidebar"</p>
            </TooltipContent>
        </Tooltip>
    }
    .into_any();

    #[cfg(not(feature = "tooltip"))]
    return view! { {button} }.into_any();
}
