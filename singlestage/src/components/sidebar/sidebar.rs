use super::*;
use crate::{
    Reactive, Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle, primitives::*,
};
use leptos::prelude::*;

/// The main collapsible sidebar panel.
#[component]
pub fn Sidebar(
    children: ChildrenFn,

    /// Set how the sidebar should collapse.
    ///
    /// Accepted values: "offcanvas" (default) | "icon" | "none"
    #[prop(optional, into)]
    collapsible: MaybeProp<String>,
    /// Set which variant of sidebar to render.
    ///
    /// Accepted values: "sidebar" (default) | "floating" | "inset"
    #[prop(optional, into)]
    variant: MaybeProp<String>,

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
    #[prop(optional, into)]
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
    #[prop(optional, into)]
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
    /// Designate an element as a popover element.
    #[prop(optional, into)]
    popover: MaybeProp<String>,
    /// Define the semantic meaning of content.
    #[prop(optional, into)]
    role: MaybeProp<String>,
    /// Assigns a slot to an element.
    #[prop(optional, into)]
    slot: MaybeProp<String>,
    /// Toggle spellcheck for this input.
    ///
    /// Accepted values: "default" | "true" | "false".
    #[prop(optional, into)]
    spellcheck: MaybeProp<String>,
    /// Define CSS to be applied to the element.
    #[prop(optional, into)]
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
    let sidebar = expect_context::<PopoverContext>();

    // client init
    let initialized = RwSignal::new(false);
    Effect::new(move || {
        sidebar.is_mobile.set(screen_is_small());

        if !sidebar.modal.get_untracked() {
            sidebar.open.set(!sidebar.is_mobile.get_untracked());
        }

        initialized.set(true);
    });

    window_event_listener(leptos::ev::resize, move |_| {
        let screen_is_small = screen_is_small();
        let sidebar_is_mobile = sidebar.is_mobile.get_untracked();

        // this should only run when breakpoint is hit
        if sidebar_is_mobile != screen_is_small {
            if screen_is_small && !sidebar.modal.get_untracked() {
                sidebar.open.set(false);
            }

            sidebar.is_mobile.set(screen_is_small);
        }
    });

    let children = StoredValue::new(children);

    let menu_id: Option<String> = if let Some(id) = id.get_untracked() {
        sidebar.target_id.set(id.clone());
        Some(id)
    } else if collapsible.get_untracked().unwrap_or_default().as_str() != "none" {
        if sidebar.target_id.get_untracked().is_empty() {
            let uuid = uuid::Uuid::new_v4();
            sidebar.target_id.set(uuid.to_string());
            Some(uuid.to_string())
        } else {
            Some(sidebar.target_id.get_untracked())
        }
    } else {
        None
    };

    if collapsible.get().unwrap_or_default().as_str() == "none" {
        return view! {
            <div class=move || {
                format!("singlestage-sidebar-collapsible-none {}", class.get().unwrap_or_default())
            }>{children.read_value()()}</div>
        }
        .into_any();
    }

    view! {
        <div
            aria_expanded=move || {
                match sidebar.open.get() {
                    true => Some("true"),
                    false => None,
                }
            }
            class=move || {
                format!(
                    "singlestage-sidebar{}{} {} {}",
                    if initialized.get() || sidebar.modal.get() { " initialized" } else { "" },
                    if (sidebar.is_mobile.get() && !sidebar.modal.get()) || !sidebar.open.get() {
                        match collapsible.get().unwrap_or_default().as_str() {
                            "icon" => " singlestage-sidebar-collapsible-icon",
                            _ => " singlestage-sidebar-collapsible-offcanvas",
                        }
                    } else {
                        ""
                    },
                    match sidebar.side.get().as_str() {
                        "right" => "singlestage-sidebar-side-right",
                        _ => "singlestage-sidebar-side-left",
                    },
                    match variant.get().unwrap_or_default().as_str() {
                        "floating" => "singlestage-sidebar-variant-floating",
                        "inset" => "singlestage-sidebar-variant-inset",
                        _ => "singlestage-sidebar-variant-sidebar",
                    },
                )
            }
        >
            <div class=move || {
                format!("singlestage-sidebar-inner {}", class.get().unwrap_or_default())
            }>{children.read_value()()}</div>
        </div>

        <Show when=move || (sidebar.is_mobile.get() && !sidebar.modal.get()) || !initialized.get()>
            <SheetContent
                class="singlestage-sidebar-mobile"
                id=menu_id.clone().unwrap_or_default()
                side=sidebar.side
            >
                <SheetHeader class="sr-only">
                    <SheetTitle>"Sidebar"</SheetTitle>
                    <SheetDescription>"Displays the mobile sidebar."</SheetDescription>
                </SheetHeader>
                <div class=move || {
                    format!("singlestage-sidebar-inner {}", class.get().unwrap_or_default())
                }>{children.read_value()()}</div>
            </SheetContent>
        </Show>
    }
    .into_any()
}
