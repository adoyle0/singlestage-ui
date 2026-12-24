#[cfg(feature = "checkbox")]
use crate::Checkbox;

#[cfg(feature = "radio")]
use crate::Radio;

use super::MenuSubContext;
use crate::{Button, Reactive, primitives::*};
use leptos::prelude::*;
use leptos::web_sys::{MouseEvent, TouchEvent};
use singlestage_macro::attrs;

#[derive(Clone, Copy)]
pub enum MenuItemPrimitiveType {
    #[cfg(feature = "checkbox")]
    Checkbox,
    Item,
    #[cfg(feature = "radio")]
    Radio,
    SubTrigger,
}

#[attrs(global)]
#[component]
pub fn MenuItemPrimitive(
    primitive_type: MenuItemPrimitiveType,

    children: Children,

    #[prop(optional, into)] checked: Reactive<bool>,
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional, into)] id: MaybeProp<String>,

    /// This component will render without styling
    #[prop(optional, into)]
    as_child: MaybeProp<bool>,
    /// Controls whether the item appears disabled and is clickable.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// Toggle whether clicking this item dismisses its parent menu
    #[prop(optional, into, default = Reactive::from(true))]
    dismiss: Reactive<bool>,
    /// Set whether or not this element should display inset from its normal position.
    #[prop(optional, into)]
    inset: MaybeProp<bool>,
    /// The value of the control. When specified in the HTML, corresponds to the initial value
    #[prop(optional, into)]
    value: MaybeProp<String>,
    /// Set the display variant of the item.
    ///
    /// Accepted values: "destructive"
    #[prop(optional, into)]
    variant: MaybeProp<String>,
) -> impl IntoView {
    let menu = expect_context::<PopoverContext>();

    let on_click = move |ev: MouseEvent| match primitive_type {
        MenuItemPrimitiveType::Item => {
            if !dismiss.get_untracked() {
                ev.prevent_default();
            } else if menu.modal.get_untracked() {
                ev.prevent_default();
                menu.open.set(!menu.open.get_untracked());
            }
        }
        #[cfg(feature = "checkbox")]
        MenuItemPrimitiveType::Checkbox => {
            if dismiss.get_untracked() {
                menu.open.set(false);
            }
        }
        #[cfg(feature = "radio")]
        MenuItemPrimitiveType::Radio => {
            if dismiss.get_untracked() {
                menu.open.set(false);
            }
        }
        MenuItemPrimitiveType::SubTrigger => {
            let sub = expect_context::<MenuSubContext>();
            if sub.modal.get_untracked() {
                ev.prevent_default();
                sub.open.set(!sub.open.get_untracked());
            }
        }
    };

    view! {
        <div
            class=move || {
                format!(
                    "{}{}{}{} {}",
                    match primitive_type {
                        MenuItemPrimitiveType::SubTrigger => "singlestage-dropdown-menu-sub-trigger",
                        _ => "singlestage-dropdown-menu-item",
                    },
                    if disabled.get() {
                        " singlestage-dropdown-menu-item-variant-disabled"
                    } else {
                        ""
                    },
                    if inset.get().unwrap_or_default() {
                        " singlestage-dropdown-menu-inset"
                    } else {
                        ""
                    },
                    match variant.get().unwrap_or_default().as_str() {
                        "destructive" => " singlestage-dropdown-menu-item-variant-destructive",
                        _ => "",
                    },
                    class.get().unwrap_or_default(),
                )
            }
            role="menuitem"

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {match primitive_type {
                MenuItemPrimitiveType::Item => {
                    if as_child.get().unwrap_or_default() {
                        children().into_any()
                    } else {
                        view! {
                            <Button
                                as_child=true
                                disabled
                                id
                                on:click=on_click
                                popovertarget=menu.target_id
                                popovertargetaction="hide"
                            >
                                {children()}
                            </Button>
                        }
                            .into_any()
                    }
                }
                MenuItemPrimitiveType::SubTrigger => {
                    let sub = expect_context::<MenuSubContext>();
                    let button_id: String = {
                        if let Some(id) = id.get_untracked() {
                            sub.trigger_id.set(id.clone());
                            id
                        } else {
                            let uuid = uuid::Uuid::new_v4();
                            sub.trigger_id.set(uuid.to_string());
                            uuid.to_string()
                        }
                    };
                    view! {
                        <Button
                            aria_controls=sub.target_id
                            aria_haspopup="menu"
                            as_child=true
                            button_type="button"
                            disabled
                            style:anchor-name=format!("--{}", &button_id)
                            id=button_id.to_owned()
                            on:click=on_click
                            popovertarget=sub.target_id
                            popovertargetaction="toggle"
                        >

                            {children()}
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
                                class="ml-auto"
                            >
                                <path d="m9 18 6-6-6-6" />
                            </svg>
                        </Button>
                    }
                        .into_any()
                }
                #[cfg(feature = "checkbox")]
                MenuItemPrimitiveType::Checkbox => {

                    view! {
                        <label aria_disabled=move || {
                            if disabled.get() { Some("true") } else { None }
                        }>
                            {children()}
                            {match primitive_type {
                                MenuItemPrimitiveType::Checkbox => {
                                    view! {
                                        <Checkbox
                                            class="singlestage-dropdown-menu-checkbox-item"
                                            checked
                                            disabled
                                            id
                                            on:click=on_click
                                            value
                                        />
                                    }
                                        .into_any()
                                }
                                _ => ().into_any(),
                            }}
                        </label>
                    }
                        .into_any()
                }
                #[cfg(feature = "radio")]
                MenuItemPrimitiveType::Radio => {
                    view! {
                        <label aria_disabled=move || {
                            if disabled.get() { Some("true") } else { None }
                        }>
                            {children()}
                            {match primitive_type {
                                MenuItemPrimitiveType::Radio => {
                                    view! {
                                        <Radio
                                            class="singlestage-dropdown-menu-radio-item"
                                            checked
                                            disabled
                                            id
                                            on:click=on_click
                                            value
                                        />
                                    }
                                        .into_any()
                                }
                                _ => ().into_any(),
                            }}
                        </label>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}
