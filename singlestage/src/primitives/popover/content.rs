#[cfg(feature = "context_menu")]
use crate::ContextMenuContext;

use super::MenuSubContext;
use crate::primitives::*;
use leptos::prelude::*;

#[derive(Clone, Copy)]
pub enum MenuContentPrimitiveType {
    Main,
    Sub,
}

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

    // GLOBAL ATTRIBUTES
    //
    /// A space separated list of keys to focus this element. The first key available on the user's
    /// keyboard layout is used.
    #[prop(optional, into)]
    accesskey: MaybeProp<String>,
    /// Sets whether the input value should be capitalized and how. If a parent `<form>` has
    /// `autocapitalize` rules set, it will override any rules set here.
    ///
    /// Accepted values: "none" or "off" | "sentences" or "on" | "words" | "characters".
    #[prop(optional, into)]
    autocapitalize: MaybeProp<String>,
    /// Grabs focus once the page has finished loading. Only one element on the page can be focused
    /// at a time.
    #[prop(optional, into)]
    autofocus: MaybeProp<bool>,
    /// Apply classes to the element.
    #[prop(into)]
    class: MaybeProp<String>,
    /// Allows client-side editing of the element by the user.
    ///
    /// Accepted values: "true" | "false" | "plaintext-only"
    #[prop(optional, into)]
    contenteditable: MaybeProp<String>,
    /// Indicate directionality of the element's text.
    ///
    /// Accepted values: "ltr" | "rtl" | "auto"
    #[prop(optional, into)]
    dir: MaybeProp<String>,
    /// Toggle whether the element can be dragged.
    #[prop(optional, into)]
    draggable: MaybeProp<bool>,
    /// Modifies the appearance of the enter key on virtual keyboards.
    #[prop(optional, into)]
    enterkeyhint: MaybeProp<String>,
    /// Expose elements in the shadow DOM to be manipulated by the DOM.
    #[prop(optional, into)]
    exportparts: MaybeProp<String>,
    /// Controls hidden status of the element.
    #[prop(optional, into)]
    hidden: MaybeProp<String>,
    /// Set the id of this element.
    #[prop(into)]
    id: MaybeProp<String>,
    /// Toggle if the browser reacts to input events from this element.
    #[prop(optional, into)]
    inert: MaybeProp<bool>,
    /// Hints to the browser of what type of virtual keyboard to display when editing this element
    /// or its children.
    #[prop(optional, into)]
    inputmode: MaybeProp<String>,
    /// Used to render a standard element as a custom element.
    #[prop(optional, into)]
    is: MaybeProp<String>,
    /// Unique global identifier of an item.
    #[prop(optional, into)]
    itemid: MaybeProp<String>,
    /// Used to add properties to an item.
    #[prop(optional, into)]
    itemprop: MaybeProp<String>,
    /// Used to associate an item with a related non-parent element that's using `itemscope`.
    #[prop(optional, into)]
    itemref: MaybeProp<String>,
    /// Used to declare that children elements are related to a particular item.
    #[prop(optional, into)]
    itemscope: MaybeProp<String>,
    /// URL of data used to define `itemprops`.
    #[prop(optional, into)]
    itemtype: MaybeProp<String>,
    /// Defines the language of an element.
    #[prop(optional, into)]
    lang: MaybeProp<String>,
    /// Cryptographic "number used once".
    #[prop(optional, into)]
    nonce: MaybeProp<String>,
    /// List of the part names of the element.
    #[prop(optional, into)]
    part: MaybeProp<String>,
    /// Assigns a slot to an element.
    #[prop(optional, into)]
    slot: MaybeProp<String>,
    /// Toggle spellcheck for this input.
    ///
    /// Accepted values: "default" | "true" | "false".
    #[prop(optional, into)]
    spellcheck: MaybeProp<String>,
    /// Define CSS to be applied to the element.
    #[prop(into)]
    style: MaybeProp<String>,
    /// Controls how an element behaves when a user navigates using the tab key.
    #[prop(optional, into)]
    tabindex: MaybeProp<usize>,
    /// Describes the content of the element to screen readers.
    #[prop(optional, into)]
    title: MaybeProp<String>,
    /// Defines localization behavior for the element.
    #[prop(optional, into)]
    translate: MaybeProp<String>,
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

    let global_attrs_1 = view! {
        <{..}
            accesskey=move || accesskey.get()
            autocapitalize=move || autocapitalize.get()
            autofocus=move || autofocus.get()
            contenteditable=move || contenteditable.get()
            dir=move || dir.get()
            draggable=move || draggable.get()
            enterkeyhint=move || enterkeyhint.get()
            exportparts=move || exportparts.get()
            hidden=move || hidden.get()
            inert=move || inert.get()
            inputmode=move || inputmode.get()
            is=move || is.get()
            itemid=move || itemid.get()
        />
    };

    let global_attrs_2 = view! {
        <{..}
            itemprop=move || itemprop.get()
            itemref=move || itemref.get()
            itemscope=move || itemscope.get()
            itemtype=move || itemtype.get()
            lang=move || lang.get()
            nonce=move || nonce.get()
            part=move || part.get()
            slot=move || slot.get()
            spellcheck=move || spellcheck.get()
            tabindex=move || tabindex.get()
            title=move || title.get()
            translate=move || translate.get()
        />
    };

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
