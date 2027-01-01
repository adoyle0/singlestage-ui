use super::*;
use crate::{
    Reactive, Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle, primitives::*,
};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The main collapsible sidebar panel.
#[component]
pub fn Sidebar(
    children: ChildrenFn,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set how the sidebar should collapse.
    ///
    /// Accepted values: "offcanvas" (default) | "icon" | "none"
    #[prop(optional, into)]
    collapsible: MaybeProp<String>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Set which variant of sidebar to render.
    ///
    /// Accepted values: "sidebar" (default) | "floating" | "inset"
    #[prop(optional, into)]
    variant: MaybeProp<String>,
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
