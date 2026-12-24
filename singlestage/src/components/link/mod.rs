// TODO: This should probably have a primitive shared with Button

#[cfg(feature = "breadcrumb")]
use crate::BreadcrumbLinkContext;

#[cfg(feature = "input_group")]
use crate::InputGroupContext;

#[cfg(feature = "sidebar")]
use crate::{SidebarContext, SidebarMenuButtonContext};

use leptos::web_sys::MouseEvent;

use crate::primitives::*;
use leptos::prelude::*;
use leptos_router::components::A;
use singlestage_macro::attrs;

#[attrs(global, a)]
/// A styled hyperlink component with contextual reactivity.
#[component]
pub fn Link(
    children: Children,

    /// This component will render without styling
    #[prop(optional, into)]
    as_child: MaybeProp<bool>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Used to calculate the link's `href` attribute. Will be resolved relative
    /// to the current route.
    #[prop(optional, into)]
    href: MaybeProp<String>,
    /// Set whether or not this `Link` should appear as something else. This is similar to
    /// `asChild`.
    ///
    /// Accepted values: "button" | "badge"
    #[prop(optional, into)]
    render_as: MaybeProp<String>,
    /// For use with `render_as`, specify the size to render the element.
    #[prop(optional, into)]
    size: MaybeProp<String>,
    /// For use with `render_as`, specify the variant of the element to render.
    #[prop(optional, into)]
    variant: MaybeProp<String>,

    // ARIA ATTRIBUTES
    //
    #[prop(optional, into)] aria_current: MaybeProp<String>,
    #[prop(optional, into)] aria_label: MaybeProp<String>,
) -> impl IntoView {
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

    #[cfg(not(feature = "popover"))]
    let on_click = move |_ev: MouseEvent| {};
    #[cfg(feature = "popover")]
    let on_click = move |ev: MouseEvent| {
        if let Some(trigger) = use_context::<TriggerContext>() {
            match trigger.trigger_type {
                TriggerType::Close | TriggerType::DialogCancel => {
                    if let Some(popover) = use_context::<PopoverContext>() {
                        popover.open.set(false);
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

    view! {
        <A
            attr:aria_current=move || aria_current.get()
            attr:aria_label=move || aria_label.get()
            attr:class=move || {
                format!(
                    "{} {}",
                    match render_as.get().unwrap_or_default().as_str() {
                        "button" => {
                            format!(
                                "singlestage-button {} {} {}{}",
                                match variant.get().unwrap_or_default().as_str() {
                                    "secondary" => "singlestage-button-variant-secondary",
                                    "outline" => "singlestage-button-variant-outline",
                                    "ghost" => "singlestage-button-variant-ghost",
                                    "link" => "singlestage-button-variant-link",
                                    "destructive" => "singlestage-button-variant-destructive",
                                    _ => {
                                        if in_input_group && variant.get().is_none() {
                                            "singlestage-button-variant-ghost"
                                        } else {
                                            "singlestage-button-variant-default"
                                        }
                                    }
                                },
                                match size.get().unwrap_or_default().as_str() {
                                    "xs" | "extra small" => "singlestage-button-size-xs",
                                    "sm" | "small" => "singlestage-button-size-sm",
                                    "lg" | "large" => "singlestage-button-size-lg",
                                    "icon" => "singlestage-button-size-icon",
                                    "xs-icon" | "icon-xs" | "icon extra small"
                                    | "extra small icon" => "singlestage-button-size-icon-xs",
                                    "sm-icon" | "icon-sm" | "icon small" | "small icon" => {
                                        "singlestage-button-size-icon-sm"
                                    }
                                    "lg-icon" | "icon-lg" | "icon large" | "large icon" => {
                                        "singlestage-button-size-icon-lg"
                                    }
                                    _ => "singlestage-button-size-default",
                                },
                                if in_input_group {
                                    format!(
                                        "singlestage-input-group-button {}",
                                        match size.get().unwrap_or_default().as_str() {
                                            "sm" => "singlestage-input-group-button-sm",
                                            "icon-xs" => "singlestage-input-group-button-icon-xs",
                                            "icon-sm" => "singlestage-input-group-button-icon-sm",
                                            _ => "singlestage-input-group-button-xs",
                                        },
                                    )
                                } else {
                                    "".to_string()
                                },
                                if in_sidebar_menu_button { " w-full" } else { "" },
                            )
                        }
                        "badge" => {
                            format!(
                                "singlestage-badge {}",
                                match variant.get().unwrap_or_default().as_str() {
                                    "secondary" => "singlestage-badge-variant-secondary",
                                    "destructive" => "singlestage-badge-variant-destructive",
                                    "outline" => "singlestage-badge-variant-outline",
                                    "ghost" => "singlestage-badge-variant-ghost",
                                    "link" => "singlestage-badge-variant-link",
                                    _ => "singlestage-badge-variant-default",
                                },
                            )
                        }
                        _ => {
                            if as_child.get().unwrap_or_default() {
                                "".to_string()
                            } else if in_sidebar_menu_button {
                                format!(
                                    "singlestage-sidebar-menu-button {} {}",
                                    match size.get().unwrap_or_default().as_str() {
                                        "sm" | "small" => "singlestage-sidebar-menu-button-size-sm",
                                        "lg" | "large" => "singlestage-sidebar-menu-button-size-lg",
                                        _ => "singlestage-sidebar-menu-button-size-default",
                                    },
                                    match variant.get().unwrap_or_default().as_str() {
                                        "outline" => {
                                            "singlestage-sidebar-menu-button-variant-outline"
                                        }
                                        _ => "singlestage-sidebar-menu-button-variant-default",
                                    },
                                )
                            } else if in_breadcrumb_link {
                                "singlestage-breadcrumb-link".to_string()
                            } else {
                                "singlestage-link".to_string()
                            }
                        }
                    },
                    class.get().unwrap_or_default(),
                )
            }
            on:click=on_click
            href=move || href.get().unwrap_or_default()

            {..a_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </A>
    }
}
