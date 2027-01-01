use crate::FieldContext;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Renders a title with label styling.
#[component]
pub fn FieldTitle(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    if let Some(field) = use_context::<FieldContext>() {
        field.has_title.set(true);
    }

    view! {
        <div
            class=move || { format!("singlestage-field-title {}", class.get().unwrap_or_default()) }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
            <Show when=move || {
                if let Some(field) = use_context::<FieldContext>() {
                    field.required.get()
                } else {
                    false
                }
            }>
                <span class="text-(--destructive)">"*"</span>
            </Show>
        </div>
    }
}
