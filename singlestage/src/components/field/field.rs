use crate::{FieldContext, Reactive, primitives::*};
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[attrs(global)]
/// The core wrapper for a single field.
/// Provides orientation control, invalid state styling, and spacing.
#[component]
pub fn Field(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Sets whether this Field is disabled
    #[prop(optional, into)]
    mut disabled: Reactive<bool>,
    /// Sets whether this Field is invalid
    #[prop(optional, into)]
    mut invalid: Reactive<bool>,
    /// Sets the display orientation.
    ///
    /// Accepted values: "vertical" | "horizontal" | "responsive". Defaults to "vertical".
    #[prop(optional, into)]
    orientation: MaybeProp<String>,
    /// Provides a visual indication that this field is required when true
    #[prop(optional, into)]
    required: Reactive<bool>,
) -> impl IntoView {
    #[cfg(feature = "checkbox")]
    if let Some(checkbox_group) = use_context::<CheckboxGroupContext>() {
        disabled = checkbox_group.disabled;
        invalid = checkbox_group.invalid;
    }

    #[cfg(feature = "radio")]
    if let Some(radio_group) = use_context::<RadioGroupContext>() {
        disabled = radio_group.disabled;
        invalid = radio_group.invalid;
    }

    let context = FieldContext {
        description_id: RwSignal::new(String::default()),
        disabled,
        has_title: RwSignal::new(false),
        input_id: RwSignal::new(String::default()),
        invalid,
        label_id: RwSignal::new(String::default()),
        orientation,
        required,
    };

    view! {
        <div
            aria_disabled=move || if disabled.get() { Some("true".to_string()) } else { None }
            aria_invalid=move || if invalid.get() { Some("true".to_string()) } else { None }
            class=move || {
                format!(
                    "singlestage-field{} {}",
                    match orientation.get().unwrap_or_default().as_str() {
                        "horizontal" => " singlestage-field-orientation-horizontal",
                        "responsive" => " singlestage-field-orientation-responsive",
                        _ => " singlestage-field-orientation-vertical",
                    },
                    class.get().unwrap_or_default(),
                )
            }
            role="group"

            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}
