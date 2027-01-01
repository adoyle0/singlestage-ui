use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
#[component]
pub fn DialogDescriptionPrimitive(
    children: Children,

    #[prop(into)] class: MaybeProp<String>,
) -> impl IntoView {
    let dialog = expect_context::<PopoverContext>();

    view! {
        <p
            class=move || {
                format!(
                    "{} {}",
                    match dialog.modal.get_untracked() {
                        true => "singlestage-alert-dialog-description",
                        false => "singlestage-dialog-description",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </p>
    }
}
