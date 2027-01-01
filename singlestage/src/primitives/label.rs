#[cfg(feature = "field")]
use crate::FieldContext;

#[allow(unused)]
use crate::primitives::*;

use crate::Reactive;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[derive(Clone, Copy, PartialEq)]
pub enum LabelPrimitiveType {
    Label,
    #[cfg(feature = "field")]
    FieldLabel,
    #[cfg(feature = "input")]
    InputLabel,
    #[cfg(feature = "popover")]
    MenuLabel,
}

#[attrs(global)]
#[component]
pub fn LabelPrimitive(
    primitive_type: LabelPrimitiveType,

    children: Children,

    // this has to be optional for some reason or we get some bs compile error that i'm not
    // debugging right now
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(into)] disabled: Reactive<bool>,
    #[prop(into)] id: MaybeProp<String>,
    #[prop(optional, into)] inset: MaybeProp<bool>,
    #[prop(into)] invalid: Reactive<bool>,
    #[prop(into)] label_for: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <label
            aria_disabled=move || {
                if disabled.get() {
                    return Some("true".to_string());
                }
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>() && field.disabled.get() {
                    return Some("true".to_string());
                }
                return None;
            }
            aria_invalid=move || {
                if invalid.get() {
                    return Some("true".to_string());
                }
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>() && field.invalid.get() {
                    return Some("true".to_string());
                }
                #[cfg(feature = "radio")]
                if let Some(radio_group) = use_context::<RadioGroupContext>()
                    && radio_group.invalid.get()
                {
                    return Some("true".to_string());
                }
                return None;
            }
            class=move || {
                format!(
                    "{} {}",
                    match primitive_type {
                        LabelPrimitiveType::Label => "singlestage-label".to_string(),
                        #[cfg(feature = "field")]
                        LabelPrimitiveType::FieldLabel => "singlestage-field-label".to_string(),
                        #[cfg(feature = "input")]
                        LabelPrimitiveType::InputLabel => "singlestage-input-label".to_string(),
                        #[cfg(feature = "popover")]
                        LabelPrimitiveType::MenuLabel => {
                            format!(
                                "singlestage-dropdown-menu-label{}",
                                if inset.get().unwrap_or_default() {
                                    " singlestage-dropdown-menu-inset"
                                } else {
                                    ""
                                },
                            )
                        }
                    },
                    class.get().unwrap_or_default(),
                )
            }
            for=move || {
                match primitive_type {
                    #[cfg(feature = "field")]
                    LabelPrimitiveType::FieldLabel => {
                        if let Some(field_context) = use_context::<FieldContext>() {
                            Some(field_context.input_id.get())
                        } else {
                            label_for.get()
                        }
                    }
                    _ => label_for.get(),
                }
            }
            id={match primitive_type {
                #[cfg(feature = "popover")]
                LabelPrimitiveType::MenuLabel => {
                    let label_id = id.get().unwrap_or(uuid::Uuid::new_v4().to_string());
                    #[cfg(feature = "popover")]
                    if let Some(group) = use_context::<MenuGroupContext>() {
                        group.heading_id.set(label_id.clone());
                    }
                    Some(label_id.to_owned())
                }
                #[cfg(feature = "field")]
                LabelPrimitiveType::FieldLabel => {
                    if let Some(field_context) = use_context::<FieldContext>() {
                        let label_id = id.get().unwrap_or(uuid::Uuid::new_v4().to_string());
                        field_context.label_id.set(label_id.clone());
                        Some(label_id.to_owned())
                    } else {
                        id.get()
                    }
                }
                _ => id.get(),
            }}

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
            <Show when=move || {
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>()
                    && primitive_type == LabelPrimitiveType::FieldLabel && !field.has_title.get()
                {
                    return field.required.get();
                }
                return false;
            }>
                <span class="text-(--destructive)">" *"</span>
            </Show>
        </label>
    }
}
