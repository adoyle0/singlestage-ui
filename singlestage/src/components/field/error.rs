use crate::{FieldContext, Reactive};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Accessible error container that accepts children or a reactive list of errors.
#[component]
pub fn FieldError(
    #[prop(optional)] children: Option<Children>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// A reactive list of errors to display.
    #[prop(optional, into)]
    errors: Reactive<Vec<String>>,
    #[prop(optional, into)] when: Reactive<bool>,
) -> impl IntoView {
    let field = expect_context::<FieldContext>();

    field
        .invalid
        .set(!errors.get_untracked().is_empty() || when.get_untracked());
    Effect::new(move || {
        field
            .invalid
            .set(!errors.get().is_empty() || when.get_untracked());
    });

    view! {
        <div
            class=move || format!("singlestage-field-error {}", class.get().unwrap_or_default())
            role="alert"
            style:display=move || {
                if field.invalid.get() || when.get() { None } else { Some("none") }
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {if let Some(children) = children { children() } else { "".into_any() }}

            <ul class="singlestage-field-error-list">
                <For each=move || errors.get() key=|error| error.clone() let(error)>
                    <li>{error}</li>
                </For>
            </ul>
        </div>
    }
}
