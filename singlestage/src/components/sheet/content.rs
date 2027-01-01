use crate::{Button, Reactive, SheetClose, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the main content section of a sheet.
#[component]
pub fn SheetContent(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Toggle whether or not a close button is shown in the corner of the sheet.
    #[prop(optional, into, default = true.into())]
    show_close_button: MaybeProp<bool>,
    /// Specify which edge of the screen to dock the sheet to.
    ///
    /// Accepted values: "top" | "right" | "bottom" | "left"
    /// Default value: "right"
    #[prop(optional, into)]
    side: Reactive<String>,
) -> impl IntoView {
    let sheet_context = expect_context::<PopoverContext>();
    let sheet_ref = NodeRef::<leptos::html::Dialog>::new();

    Effect::new(move || {
        if let Some(overlay) = sheet_ref.get() {
            match sheet_context.open.get() {
                true => {
                    let _ = overlay.show_modal();
                }
                false => {
                    overlay.close();
                }
            }
        }
    });

    view! {
        <dialog
            class="singlestage-sheet-overlay"
            closedby=move || { if sheet_context.modal.get() { "closerequest" } else { "any" } }
            node_ref=sheet_ref
            on:close=move |_| {
                sheet_context.open.set(false);
            }
            id={
                let target_id = sheet_context.target_id.get_untracked();
                if !target_id.is_empty() {
                    Some(target_id)
                } else if let Some(id) = id.get_untracked() {
                    sheet_context.target_id.set(id.clone());
                    Some(id)
                } else {
                    let id = uuid::Uuid::new_v4();
                    sheet_context.target_id.set(id.to_string());
                    Some(id.to_string())
                }
            }
        >

            <aside
                class=move || {
                    format!(
                        "singlestage-sheet-content {} {}",
                        match side.get().as_str() {
                            "top" => "singlestage-sheet-side-top",
                            "bottom" => "singlestage-sheet-side-bottom",
                            "left" => "singlestage-sheet-side-left",
                            _ => "singlestage-sheet-side-right",
                        },
                        class.get().unwrap_or_default(),
                    )
                }

                {..global_attrs_1}
                {..global_attrs_2}
            >
                {children()}
                {if show_close_button.get().unwrap_or_default() {
                    view! {
                        <SheetClose>
                            <Button variant="ghost" class="singlestage-sheet-close" size="icon-sm">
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
                                    class="lucide lucide-x-icon lucide-x"
                                >
                                    <path d="M18 6 6 18" />
                                    <path d="m6 6 12 12" />
                                </svg>
                                <span class="sr-only">"Close"</span>
                            </Button>
                        </SheetClose>
                    }
                        .into_any()
                } else {
                    "".into_any()
                }}
            </aside>
        </dialog>
    }
}
