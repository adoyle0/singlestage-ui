// TODO: This should probably have a primitive shared with Link

#[cfg(feature = "breadcrumb")]
use crate::BreadcrumbLinkContext;

#[cfg(feature = "collapsible")]
use crate::CollapsibleContext;

#[cfg(feature = "field")]
use crate::FieldContext;

#[cfg(feature = "input_group")]
use crate::InputGroupContext;

#[cfg(feature = "sidebar")]
use crate::{SidebarContext, SidebarMenuButtonContext};

#[cfg(feature = "tooltip")]
use crate::TooltipContext;

use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use leptos::web_sys::MouseEvent;
use singlestage_macro::attrs;

#[attrs(global, button)]
/// Creates a button.
#[component]
pub fn Button(
    children: Children,

    /// This component will render without styling
    #[prop(optional, into)]
    as_child: MaybeProp<bool>,
    /// Renamed `button` `type` attribute to avoid name collisions
    #[prop(optional, into)]
    button_type: MaybeProp<String>,
    /// Toggle whether clicking this button dismisses its parent popover
    #[prop(optional, into, default = Reactive::from(true))]
    dismiss: Reactive<bool>,
    /// Whether the input is invalid
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    /// The size of the button. Leave this empty for the default size.
    /// Sizes: small | large | icon | sm-icon | lg-icon
    #[prop(optional, into)]
    size: MaybeProp<String>,
    /// The display variant of the button. Defaults to `primary`
    /// Variants: "primary" | "secondary" | "outline" | "ghost" | "link" | "destructive"
    #[prop(optional, into)]
    variant: MaybeProp<String>,

    #[prop(optional, into)] command: MaybeProp<String>,
    #[prop(optional, into)] commandfor: Reactive<String>,
    #[prop(optional, into)] disabled: Reactive<bool>,
    #[prop(optional, into)] popovertarget: Reactive<String>,
    #[prop(optional, into)] popovertargetaction: Reactive<String>,

    // ARIA ATTRIBUTES
    //
    #[prop(optional, into)] aria_controls: Reactive<String>,
    #[prop(optional, into)] aria_current: MaybeProp<String>,
    #[prop(optional, into)] aria_haspopup: Reactive<String>,
    /// Provide a custom accessible name for this element.
    #[prop(optional, into)]
    aria_label: MaybeProp<String>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole
    /// document.
    #[prop(optional, into)]
    id: Reactive<String>,
) -> impl IntoView {
    let update_disabled = move || {
        #[cfg(feature = "field")]
        if let Some(field) = use_context::<FieldContext>() {
            let is_disabled = field.disabled.get();
            disabled.set(is_disabled);
            return is_disabled;
        }
        return disabled.get();
    };

    let update_invalid = move || {
        #[cfg(feature = "field")]
        if let Some(field) = use_context::<FieldContext>() {
            let is_invalid = field.invalid.get();
            invalid.set(is_invalid);
            return is_invalid;
        }
        return invalid.get();
    };

    #[cfg(feature = "breadcrumb")]
    let in_breadcrumb_link: bool = use_context::<BreadcrumbLinkContext>().is_some();
    #[cfg(not(feature = "breadcrumb"))]
    let in_breadcrumb_link: bool = false;

    #[cfg(feature = "input_group")]
    let in_input_group: bool = use_context::<InputGroupContext>().is_some();
    #[cfg(not(feature = "input_group"))]
    let in_input_group: bool = false;

    #[cfg(feature = "sidebar")]
    let in_sidebar_menu_button: bool = use_context::<SidebarMenuButtonContext>().is_some();
    #[cfg(not(feature = "sidebar"))]
    let in_sidebar_menu_button: bool = false;

    let is_trigger: bool = use_context::<TriggerContext>().is_some();

    let on_click = move |ev: MouseEvent| {
        #[cfg(feature = "popover")]
        if let Some(trigger) = use_context::<TriggerContext>() {
            match trigger.trigger_type {
                TriggerType::Close | TriggerType::DialogCancel => {
                    if let Some(popover) = use_context::<PopoverContext>()
                        && popover.modal.get_untracked()
                    {
                        ev.prevent_default();
                        popover.open.set(false);
                    }
                }
                #[cfg(feature = "collapsible")]
                TriggerType::Collapsible => {
                    let collapsible = expect_context::<CollapsibleContext>();
                    collapsible.open.set(!collapsible.open.get_untracked());
                }
                #[cfg(feature = "sidebar")]
                TriggerType::Sidebar => {
                    let sidebar = expect_context::<SidebarContext>();
                    sidebar.open.set(!sidebar.open.get_untracked());
                }
                TriggerType::Menu | TriggerType::Dialog | TriggerType::Popover => {
                    if let Some(popover) = use_context::<PopoverContext>()
                        && popover.modal.get_untracked()
                    {
                        ev.prevent_default();
                        popover.open.set(!popover.open.get_untracked());
                    }
                }
                _ => {}
            }
        }
        #[cfg(feature = "sidebar")]
        if in_sidebar_menu_button
            && let Some(sidebar) = use_context::<SidebarContext>()
            && sidebar.is_mobile.get_untracked()
            && !sidebar.modal.get_untracked()
        {
            sidebar.open.set(false);
        }
    };

    #[cfg(not(feature = "popover"))]
    let button_id: Option<String> = {
        if id.get_untracked().is_empty() {
            None
        } else {
            Some(id.get_untracked())
        }
    };
    #[cfg(feature = "popover")]
    let button_id: Option<String> = {
        let id = id.get_untracked();

        if let Some(trigger) = use_context::<TriggerContext>() {
            match trigger.trigger_type {
                TriggerType::Collapsible => None,
                TriggerType::Menu | TriggerType::Dialog | TriggerType::Popover => {
                    if let Some(popover) = use_context::<PopoverContext>() {
                        if popover.trigger_id.get_untracked().is_empty() {
                            if id.is_empty() {
                                let uuid = uuid::Uuid::new_v4();
                                popover.trigger_id.set(uuid.to_string());
                                Some(uuid.to_string())
                            } else {
                                popover.trigger_id.set(id.clone());
                                Some(id)
                            }
                        } else {
                            Some(popover.trigger_id.get_untracked())
                        }
                    } else {
                        None
                    }
                }
                _ => None,
            }
        } else if !id.is_empty() {
            Some(id)
        } else {
            None
        }
    };

    #[cfg(feature = "popover")]
    let target_id = move || {
        if let Some(trigger) = use_context::<TriggerContext>() {
            match trigger.trigger_type {
                TriggerType::Collapsible => None,
                _ => {
                    if let Some(popover) = use_context::<PopoverContext>() {
                        Some(popover.target_id.get())
                    } else {
                        None
                    }
                }
            }
        } else {
            None
        }
    };
    #[cfg(not(feature = "popover"))]
    let target_id = move || {
        if false { Some("".to_string()) } else { None }
    };

    view! {
        <button
            aria_controls=move || {
                let aria_controls = aria_controls.get();
                if !aria_controls.is_empty() { Some(aria_controls) } else { target_id() }
            }

            aria_current=move || aria_current.get()
            aria_disabled=move || { if update_disabled() { Some("true") } else { None } }
            aria_expanded=move || {
                #[cfg(feature = "popover")]
                if let Some(trigger) = use_context::<TriggerContext>() {
                    match trigger.trigger_type {
                        #[cfg(feature = "collapsible")]
                        TriggerType::Collapsible => {
                            let context = expect_context::<CollapsibleContext>();
                            if context.open.get() { Some("true".to_string()) } else { None }
                        }
                        TriggerType::Popover | TriggerType::Menu => {
                            let context = expect_context::<PopoverContext>();
                            if context.open.get() { Some("true".to_string()) } else { None }
                        }
                        _ => None,
                    }
                } else {
                    None
                }
            }
            aria_haspopup=move || {
                #[cfg(feature = "popover")]
                if let Some(trigger) = use_context::<TriggerContext>() {
                    match trigger.trigger_type {
                        TriggerType::Collapsible => None,
                        _ => {
                            if let Some(popover) = use_context::<PopoverContext>()
                                && !popover.modal.get()
                            {
                                match trigger.trigger_type {
                                    TriggerType::Menu => Some("menu"),
                                    _ => None,
                                }
                            } else {
                                None
                            }
                        }
                    }
                } else {
                    None
                }
            }
            aria_invalid=move || { if update_invalid() { Some("true") } else { None } }
            aria_label=move || aria_label.get()
            class=move || {
                if as_child.get().unwrap_or_default() {
                    if in_breadcrumb_link {
                        format!("singlestage-breadcrumb-link {}", class.get().unwrap_or_default())
                    } else {
                        class.get().unwrap_or_default()
                    }
                } else if in_sidebar_menu_button {
                    format!(
                        "singlestage-sidebar-menu-button {} {} {}",
                        match size.get().unwrap_or_default().as_str() {
                            "sm" | "small" => "singlestage-sidebar-menu-button-size-sm",
                            "lg" | "large" => "singlestage-sidebar-menu-button-size-lg",
                            _ => "singlestage-sidebar-menu-button-size-default",
                        },
                        match variant.get().unwrap_or_default().as_str() {
                            "outline" => "singlestage-sidebar-menu-button-variant-outline",
                            _ => "singlestage-sidebar-menu-button-variant-default",
                        },
                        class.get().unwrap_or_default(),
                    )
                } else {
                    let size = format!(
                        "{}{}",
                        match size.get().unwrap_or_default().as_str() {
                            "xs" | "extra small" => "singlestage-button-size-xs",
                            "sm" | "small" => "singlestage-button-size-sm",
                            "lg" | "large" => "singlestage-button-size-lg",
                            "icon" => "singlestage-button-size-icon",
                            "xs-icon" | "icon-xs" | "icon extra small" | "extra small icon" => {
                                "singlestage-button-size-icon-xs"
                            }
                            "sm-icon" | "icon-sm" | "icon small" | "small icon" => {
                                "singlestage-button-size-icon-sm"
                            }
                            "lg-icon" | "icon-lg" | "icon large" | "large icon" => {
                                "singlestage-button-size-icon-lg"
                            }
                            _ => "singlestage-button-size-default",
                        },
                        if in_input_group {
                            match size.get().unwrap_or_default().as_str() {
                                "sm" | "small" => " singlestage-input-group-button-sm",
                                "icon-xs" | "xs-icon" => " singlestage-input-group-button-icon-xs",
                                "icon-sm" | "sm-icon" => " singlestage-input-group-button-icon-sm",
                                _ => " singlestage-input-group-button-xs",
                            }
                        } else {
                            ""
                        },
                    );
                    format!(
                        "singlestage-button{}{} {} {} {}",
                        if in_input_group { " singlestage-input-group-button" } else { "" },
                        if is_trigger { " singlestage-trigger" } else { "" },
                        match variant.get().unwrap_or_default().as_str() {
                            "secondary" => "singlestage-button-variant-secondary",
                            "outline" => "singlestage-button-variant-outline",
                            "ghost" => "singlestage-button-variant-ghost",
                            "link" => "singlestage-button-variant-link",
                            "destructive" => "singlestage-button-variant-destructive",
                            _ => {
                                if let Some(trigger) = use_context::<TriggerContext>()
                                    && trigger.trigger_type == TriggerType::DialogCancel
                                {
                                    "singlestage-button-variant-outline"
                                } else if in_input_group && variant.get().is_none() {
                                    "singlestage-button-variant-ghost"
                                } else {
                                    "singlestage-button-variant-default"
                                }
                            }
                        },
                        size,
                        class.get().unwrap_or_default(),
                    )
                }
            }
            command=move || {
                if let Some(command) = command.get() {
                    Some(command)
                } else if let Some(target) = use_context::<TriggerContext>() {
                    match target.trigger_type {
                        TriggerType::Dialog => Some("show-modal".to_string()),
                        TriggerType::Sidebar => Some("toggle-popover".to_string()),
                        TriggerType::Close | TriggerType::DialogCancel => Some("close".to_string()),
                        _ => None,
                    }
                } else {
                    None
                }
            }
            commandfor={move || {
                #[cfg(not(feature = "popover"))]
                if commandfor.get().is_empty() {
                    return None;
                } else {
                    return Some(commandfor.get())
                };
                #[cfg(feature = "popover")]
                if let Some(trigger) = use_context::<TriggerContext>() {
                    match trigger.trigger_type {
                        TriggerType::Dialog
                        | TriggerType::Close
                        | TriggerType::DialogCancel
                        | TriggerType::Sidebar => {
                            if let Some(popover) = use_context::<PopoverContext>()
                                && !popover.modal.get()
                            {
                                target_id()
                            } else {
                                None
                            }
                        }
                        _ => None,
                    }
                } else {
                    None
                }
            }}
            disabled=update_disabled
            prop:disabled=update_disabled
            style:anchor-name={
                #[cfg(not(feature = "popover"))] if false { Some("".to_string()) } else { None }
                #[cfg(feature = "popover")]
                if let Some(target) = use_context::<TriggerContext>() {
                    match target.trigger_type {
                        TriggerType::Menu | TriggerType::Popover => {
                            if let Some(id) = &button_id { Some(format!("--{}", id)) } else { None }
                        }
                        _ => None,
                    }
                } else {
                    None
                }
            }
            id=button_id
            on:click=on_click
            popovertarget=move || {
                if !popovertarget.get().is_empty() {
                    Some(popovertarget.get())
                } else {
                    target_id()
                }
            }
            popovertargetaction=move || {
                #[cfg(not(feature = "popover"))]
                if popovertargetaction.get().is_empty() {
                    return None;
                } else {
                    return Some(popovertargetaction.get())
                };
                #[cfg(feature = "popover")]
                if let Some(trigger) = use_context::<TriggerContext>() {
                    match trigger.trigger_type {
                        TriggerType::Collapsible => None,
                        TriggerType::Sidebar => None,
                        _ => {
                            if let Some(popover) = use_context::<PopoverContext>()
                                && !popover.modal.get()
                            {
                                match trigger.trigger_type {
                                    TriggerType::Menu => Some("toggle".to_string()),
                                    _ => None,
                                }
                            } else {
                                None
                            }
                        }
                    }
                } else {
                    None
                }
            }
            type=move || { if is_trigger { Some("button".to_string()) } else { button_type.get() } }

            {..button_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </button>
    }
}
