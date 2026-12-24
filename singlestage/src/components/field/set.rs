use crate::{FieldSetContext, Reactive};
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[attrs(global, fieldset)]
/// Container that renders a semantic fieldset with spacing presets.
#[component]
pub fn FieldSet(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Toggle whether or not the input is disabled.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
) -> impl IntoView {
    view! {
        <fieldset
            class=move || { format!("singlestage-field-set {}", class.get().unwrap_or_default()) }
            disabled=move || disabled.get()

            {..fieldset_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=FieldSetContext {}>{children()}</Provider>
        </fieldset>
    }
}
