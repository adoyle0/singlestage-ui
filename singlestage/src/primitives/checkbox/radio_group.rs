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

    #[prop(into)] class: MaybeProp<String>,
    #[prop(into)] default: MaybeProp<String>,
    #[prop(into)] disabled: Reactive<bool>,
    #[prop(into)] invalid: Reactive<bool>,
    #[prop(into)] name: MaybeProp<String>,
    #[prop(into)] value: Reactive<String>,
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

            {..fieldset_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=context>{children()}</Provider>
        </fieldset>
    }
}
