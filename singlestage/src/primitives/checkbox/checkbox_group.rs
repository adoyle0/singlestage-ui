use crate::Reactive;
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[derive(Clone)]
pub(crate) struct CheckboxGroupContext {
    pub name: String,
    pub disabled: Reactive<bool>,
    pub invalid: Reactive<bool>,
    pub value: Reactive<Vec<String>>,
}

#[derive(Clone, Copy)]
pub enum CheckboxGroupPrimitiveType {
    Normal,
    #[cfg(feature = "field")]
    Field,
    #[cfg(feature = "popover")]
    Menu,
}

#[attrs(global, fieldset)]
#[component]
pub fn CheckboxGroupPrimitive(
    primitive_type: CheckboxGroupPrimitiveType,

    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set or update the disabled state of the checkbox group.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// Set or update the invalid state of the checkbox group.
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    /// Reactive signal coupled to the current selected value of the checkbox group.
    #[prop(optional, into)]
    value: Reactive<Vec<String>>,
) -> impl IntoView {
    let context = CheckboxGroupContext {
        disabled,
        invalid,
        name: name
            .get_untracked()
            .unwrap_or(uuid::Uuid::new_v4().to_string()),
        value,
    };

    view! {
        <fieldset
            aria_invalid=move || { if invalid.get() { Some("true") } else { None } }
            class=move || {
                format!(
                    "{}{}",
                    match primitive_type {
                        CheckboxGroupPrimitiveType::Normal => "singlestage-checkbox-group ",
                        #[cfg(feature = "field")]
                        CheckboxGroupPrimitiveType::Field => "singlestage-field-group ",
                        #[cfg(feature = "popover")]
                        CheckboxGroupPrimitiveType::Menu => "",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..fieldset_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=context>{children()}</Provider>
        </fieldset>
    }
}
