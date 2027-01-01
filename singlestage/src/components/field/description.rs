use crate::FieldContext;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Helper text slot that automatically balances long lines in horizontal layouts.
#[component]
pub fn FieldDescription(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
) -> impl IntoView {
    let uuid = uuid::Uuid::new_v4();

    view! {
        <p
            class=move || {
                format!("singlestage-field-description {}", class.get().unwrap_or_default())
            }
            id={if let Some(field) = use_context::<FieldContext>() {
                let description_id;
                if let Some(id) = id.get_untracked() {
                    description_id = id;
                } else {
                    description_id = uuid.to_string()
                };
                field.description_id.set(description_id.clone());
                Some(description_id)
            } else {
                id.get_untracked()
            }}

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </p>
    }
}
