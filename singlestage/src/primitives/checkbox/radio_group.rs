use crate::Reactive;
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[derive(Clone)]
pub(crate) struct RadioGroupContext {
    pub name: String,
    pub disabled: Reactive<bool>,
    pub invalid: Reactive<bool>,
    pub value: Reactive<String>,
}

#[derive(Clone, Copy)]
pub enum RadioGroupPrimitiveType {
    Normal,
    #[cfg(feature = "field")]
    Field,
    #[cfg(feature = "popover")]
    Menu,
}

#[attrs(global, fieldset)]
#[component]
pub fn RadioGroupPrimitive(
    primitive_type: RadioGroupPrimitiveType,

    children: Children,

    /// Set or update the default value.
    #[prop(optional, into)]
    default: MaybeProp<String>,
    /// Toggle whether or not the input is disabled.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// Set or update the invalid state of the radio group.
    #[prop(optional, into)]
    invalid: Reactive<bool>,
    /// Reactive signal coupled to the current selected value of the radio group.
    #[prop(optional, into)]
    value: Reactive<String>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    if let Some(default) = default.get_untracked() {
        value.set(default)
    };

    let context = RadioGroupContext {
        name: name
            .get_untracked()
            .unwrap_or(uuid::Uuid::new_v4().to_string()),
        disabled,
        invalid,
        value,
    };

    view! {
        <fieldset
            aria_invalid=move || { if invalid.get() { Some("true") } else { None } }
            class=move || {
                format!(
                    "{}{}",
                    match primitive_type {
                        RadioGroupPrimitiveType::Normal => "singlestage-radio-group ",
                        #[cfg(feature = "field")]
                        RadioGroupPrimitiveType::Field => "singlestage-field-group ",
                        #[cfg(feature = "popover")]
                        RadioGroupPrimitiveType::Menu => "",
                    },
                    class.get().unwrap_or_default(),
                )
            }
            disabled=move || disabled.get()

            {..global_attrs_1}
            {..global_attrs_2}
            {..fieldset_attrs}
        >
            <Provider value=context>{children()}</Provider>
        </fieldset>
    }
}
