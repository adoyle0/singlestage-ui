#[cfg(feature = "context_menu")]
use crate::ContextMenuContext;

use super::MenuSubContext;
use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[derive(Clone, Copy)]
pub enum MenuContentPrimitiveType {
    Main,
    Sub,
}

#[attrs(global)]
#[component]
pub fn MenuContentPrimitive(
    primitive_type: MenuContentPrimitiveType,

    children: Children,

    /// Set how to align the popover
    ///
    /// Accepted values: "start" | "center" | "end"
    /// Default is "start"
    #[prop(optional, into)]
    align: MaybeProp<String>,
    /// Set which side the popover opens relative to the trigger
    ///
    /// Accepted values: "top" | "right" | "bottom" | "left"
    /// Default is "bottom"
    #[prop(optional, into)]
    side: MaybeProp<String>,

    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] id: MaybeProp<String>,
) -> impl IntoView {
    let menu = expect_context::<PopoverContext>();

    let menu_ref = NodeRef::<leptos::html::Menu>::new();

    Effect::new(move || {
        if let Some(popover) = menu_ref.get() {
            if let Some(sub) = use_context::<MenuSubContext>() {
                let _ = popover.toggle_popover_with_force(sub.open.get());
            } else {
                let _ = popover.toggle_popover_with_force(menu.open.get());
            };
        }
    });

    #[cfg(feature = "context_menu")]
    let is_context_menu: bool = use_context::<ContextMenuContext>().is_some();
    #[cfg(not(feature = "context_menu"))]
    let is_context_menu: bool = false;

    view! {
        <menu
            class=move || {
                format!(
                    "singlestage-dropdown-menu-content{} singlestage-popover {} {}",
                    match primitive_type {
                        MenuContentPrimitiveType::Sub => {
                            " singlestage-dropdown-menu-sub-content".to_owned()
                        }
                        MenuContentPrimitiveType::Main => "".to_owned(),
                    },
                    format!(
                        "singlestage-popover-animations {} {}",
                        match side.get().unwrap_or_default().as_str() {
                            "top" => "singlestage-popover-top",
                            "right" | "right-bottom" => "singlestage-popover-right",
                            "right-top" => "singlestage-popover-right-top",
                            "left" | "left-bottom" => "singlestage-popover-left",
                            "left-top" => "singlestage-popover-left-top",
                            _ => {
                                match primitive_type {
                                    MenuContentPrimitiveType::Sub => "singlestage-popover-right",
                                    MenuContentPrimitiveType::Main => "singlestage-popover-bottom",
                                }
                            }
                        },
                        match align.get().unwrap_or_default().as_str() {
                            "center" => "singlestage-popover-center",
                            "end" => "singlestage-popover-end",
                            _ => "singlestage-popover-start",
                        },
                    ),
                    class.get().unwrap_or_default(),
                )
            }
            id={
                let menu_id = id.get().unwrap_or(uuid::Uuid::new_v4().to_string());
                if let Some(sub) = use_context::<MenuSubContext>() {
                    sub.target_id.set(menu_id.clone());
                } else {
                    menu.target_id.set(menu_id.clone());
                }
                menu_id
            }
            node_ref=menu_ref
            on:contextmenu=move |ev| {
                #[cfg(feature = "context_menu")]
                if use_context::<ContextMenuContext>().is_some() {
                    ev.prevent_default();
                }
            }
            popover=move || {
                match primitive_type {
                    #[cfg(feature = "context_menu")]
                    MenuContentPrimitiveType::Main => {
                        if menu.modal.get() || use_context::<ContextMenuContext>().is_some() {
                            "manual"
                        } else {
                            "auto"
                        }
                    }
                    _ => "auto",
                }
            }
            role="menu"
            style=move || {
                match primitive_type {
                    #[cfg(feature = "context_menu")]
                    MenuContentPrimitiveType::Main => {
                        if let Some(context_menu) = use_context::<ContextMenuContext>() {
                            return Some(
                                format!(
                                    "left: {}px; top: {}px; {}",
                                    context_menu.x.get(),
                                    context_menu.y.get(),
                                    style.get().unwrap_or_default(),
                                ),
                            );
                        } else {
                            return style.get();
                        }
                    }
                    _ => {
                        return style.get();
                    }
                }
            }
            style:position-anchor=move || {
                match primitive_type {
                    MenuContentPrimitiveType::Sub => {
                        let sub = expect_context::<MenuSubContext>();
                        format!("--{}", sub.trigger_id.get())
                    }
                    MenuContentPrimitiveType::Main => format!("--{}", menu.trigger_id.get()),
                }
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </menu>
    }
}
