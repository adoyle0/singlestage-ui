#[cfg(feature = "button")]
use crate::{Button, DialogClose};

use crate::primitives::*;
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[attrs(global)]
#[component]
pub fn DialogContentPrimitive(
    children: Children,

    #[prop(into)] alert: bool,
    #[prop(into)] class: MaybeProp<String>,
    #[prop(into)] close_button: MaybeProp<bool>,
    #[prop(into)] id: MaybeProp<String>,
    #[prop(optional, into)] size: MaybeProp<String>,
) -> impl IntoView {
    let dialog_context = expect_context::<PopoverContext>();
    let dialog_ref = NodeRef::<leptos::html::Dialog>::new();

    Effect::new(move || {
        if let Some(dialog) = dialog_ref.get() {
            match dialog_context.open.get() {
                true => {
                    let _ = dialog.show_modal();
                }
                false => {
                    dialog.close();
                }
            }
        }
    });

    view! {
        <dialog
            class=move || {
                format!(
                    "{}{} {}",
                    match alert {
                        true => "singlestage-alert-dialog-overlay",
                        false => "singlestage-dialog-overlay",
                    },
                    if alert {
                        match size.get().unwrap_or_default().as_str() {
                            "sm" => " singlestage-alert-dialog-size-sm",
                            _ => " singlestage-alert-dialog-size-default",
                        }
                    } else {
                        ""
                    },
                    class.get().unwrap_or_default(),
                )
            }
            closedby=move || {
                if alert || dialog_context.modal.get() { "closerequest" } else { "any" }
            }
            node_ref=dialog_ref
            on:close=move |_| {
                if dialog_context.modal.get_untracked() {
                    dialog_context.open.set(false);
                }
            }
            id={if dialog_context.target_id.get_untracked().is_empty() {
                let id = id.get_untracked().unwrap_or(uuid::Uuid::new_v4().to_string());
                dialog_context.target_id.set(id.clone());
                Some(id)
            } else {
                id.get_untracked()
            }}

            {..global_attrs_1}
            {..global_attrs_2}
        >
            <div class={if alert {
                "singlestage-alert-dialog-content"
            } else {
                "singlestage-dialog-content"
            }}>
                {children()}
                {move || {
                    #[cfg(feature = "button")]
                    if close_button.get().unwrap_or(!alert) {
                        return view! {
                            <DialogClose>
                                <Button
                                    button_type="button"
                                    class="singlestage-dialog-close"
                                    variant="ghost"
                                    size="icon-sm"
                                >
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
                            </DialogClose>
                        }
                            .into_any();
                    } else {
                        "".into_any()
                    }
                }}
            </div>
        </dialog>
    }
}
