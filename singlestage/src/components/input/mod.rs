#[cfg(feature = "field")]
use crate::FieldContext;

#[cfg(feature = "input_group")]
use crate::InputGroupContext;

#[cfg(feature = "sidebar")]
use crate::SidebarGroupContext;

use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, input)]
/// A text input component for forms and user data entry with built-in styling and accessibility features.
#[component]
pub fn Input(
    #[prop(optional)] children: Option<Children>,

    /// Provide a custom accessible name for this element.
    #[prop(optional, into)]
    aria_label: MaybeProp<String>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Sets the default value of the element. Setting `value` sets this once at page load.
    /// Use this for subsequent updates.
    #[prop(optional, into)]
    default: MaybeProp<String>,
    /// The `disabled` attribute indicates whether the element is disabled.
    #[prop(optional, into)]
    mut disabled: Reactive<bool>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Set the input type. Supported types: `color`, `date`, `datetime-local`, `email`, `file`,
    /// `hidden`, `image`, `month`, `number`, `password`, `search`, `tel`, `text`, `time`, `url`,
    /// `week`.
    #[prop(optional, into)]
    input_type: MaybeProp<String>,
    /// Toggle invalid appearance.
    #[prop(optional, into)]
    mut invalid: Reactive<bool>,
    /// A reactive reference to a DOM node that can be used with the node_ref attribute.
    #[prop(optional, into)]
    node_ref: MaybeProp<NodeRef<leptos::html::Input>>,
    /// The `placeholder` attribute provides a short hint that describes the expected value of the input element.
    #[prop(optional, into)]
    placeholder: MaybeProp<String>,
    /// The `required` attribute indicates that the user must fill in the input element before submitting the form.
    #[prop(optional, into)]
    mut required: Reactive<bool>,
    /// The reactive value signal of this input. Also sets initial `default` value, but doesn't
    /// update it.
    #[prop(optional, into)]
    value: Reactive<String>,
) -> impl IntoView {
    let supported_types = [
        "color",
        "date",
        "datetime-local",
        "email",
        "file",
        "hidden",
        "image",
        "month",
        "number",
        "password",
        "search",
        "tel",
        "text",
        "time",
        "url",
        "week",
    ];

    let input_ref = {
        if let Some(node_ref) = node_ref.get_untracked() {
            node_ref
        } else {
            NodeRef::<leptos::html::Input>::new()
        }
    };

    let update_default = move || {
        if let Some(val) = default.get() {
            if let Some(input) = input_ref.get() {
                input.set_default_value(&val);
            }

            value.set(val);
        }

        default.get()
    };

    let on_input = move |ev: leptos::web_sys::Event| {
        let input_value = event_target_value(&ev);

        let val = match input_type.get_untracked().unwrap_or_default().as_str() {
            "number" => {
                let decimal = '.';

                if step.get_untracked().unwrap_or_default().contains(decimal)
                    && let Some(input_precision) = input_value.split(decimal).next_back()
                    && let Some(step_precision) = step
                        .get_untracked()
                        .unwrap_or_default()
                        .split(decimal)
                        .next_back()
                {
                    if input_precision.len() < step_precision.len()
                        || !input_value.contains(decimal)
                    {
                        // User is not done typing
                        return;
                    }

                    format!(
                        "{:.*}",
                        step_precision.len(),
                        input_value.parse::<f64>().unwrap()
                    )
                } else {
                    input_value
                }
            }
            _ => input_value,
        };

        value.set(val);
    };

    let input_id = uuid::Uuid::new_v4();
    let label_id = uuid::Uuid::new_v4();

    let has_children: bool = children.is_some();

    #[cfg(feature = "field")]
    if let Some(field) = use_context::<FieldContext>() {
        disabled = field.disabled;
        invalid = field.invalid;
        required = field.required;
    }

    #[cfg(feature = "field")]
    let in_field: bool = use_context::<FieldContext>().is_some();
    #[cfg(not(feature = "field"))]
    let in_field: bool = false;

    #[cfg(feature = "input_group")]
    let in_input_group: bool = use_context::<InputGroupContext>().is_some();
    #[cfg(not(feature = "input_group"))]
    let in_input_group: bool = false;

    #[cfg(feature = "sidebar")]
    let in_sidebar_group: bool = use_context::<SidebarGroupContext>().is_some();
    #[cfg(not(feature = "sidebar"))]
    let in_sidebar_group: bool = false;

    let custom_attrs = view! {
        <{..}
            aria_describedby=move || {
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>() {
                    let description_id = field.description_id.get();
                    if description_id.is_empty() {
                        return None
                    } else {
                        return Some(description_id)
                    }
                }
                if false { return Some("".to_string()) } else { return None }
            }
            aria_disabled=move || { if disabled.get() { Some("true") } else { None } }
            aria_invalid=move || { if invalid.get() { Some("true") } else { None } }
            aria_label=move || aria_label.get()
            aria_labelledby=move || {
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>() {
                    return Some(field.label_id.get());
                }
                if has_children {
                    return Some(label_id.to_string());
                }
                if false { return Some("".to_string()) } else { return None }
            }
            class=move || {
                format!(
                    "singlestage-input{}{} {}",
                    if in_input_group {
                        " singlestage-input-group-input singlestage-input-group-control"
                    } else {
                        ""
                    },
                    if in_sidebar_group { " singlestage-sidebar-input" } else { "" },
                    class.get().unwrap_or_default(),
                )
            }
            default=update_default
            prop:default=update_default
            disabled=move || disabled.get()
            prop:disabled=move || disabled.get()
            id={
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>() {
                    if let Some(id) = id.get_untracked() {
                        field.input_id.set(id.clone());
                        Some(id)
                    } else {
                        field.input_id.set(input_id.to_string());
                        Some(input_id.to_string())
                    }
                } else {
                    None
                }
                #[cfg(not(feature = "field"))]
                if let Some(id) = id.get_untracked() {
                    Some(id)
                } else if has_children {
                    Some(input_id.to_string())
                } else {
                    None
                }
            }
            node_ref=input_ref
            on:input=on_input
            required=move || required.get()
            prop:required=move || required.get()
            type=move || {
                let input_type = input_type.get().unwrap_or_default();
                if supported_types.contains(&input_type.as_str()) {
                    input_type
                } else {
                    "text".to_string()
                }
            }
            value=default.get_untracked().unwrap_or(value.get_untracked())
            prop:value=move || value.get()
        />
    };

    if let Some(children) = children {
        #[cfg(feature = "field")]
        if in_field {
            return view! {
                <LabelPrimitive
                    primitive_type=LabelPrimitiveType::FieldLabel

                    class
                    disabled
                    id=label_id.to_string()
                    invalid
                    label_for=id.get_untracked().unwrap_or(input_id.to_string())
                >
                    {children()}
                </LabelPrimitive>
                <input {..global_attrs_1} {..global_attrs_2} {..input_attrs} {..custom_attrs} />
            }
            .into_any();
        }
        #[cfg(feature = "label")]
        return view! {
            <LabelPrimitive
                primitive_type=LabelPrimitiveType::InputLabel

                class
                disabled
                id=label_id.to_string()
                invalid
                label_for=id.get_untracked().unwrap_or(input_id.to_string())
            >
                {children()}
            </LabelPrimitive>
            <input {..global_attrs_1} {..global_attrs_2} {..input_attrs} {..custom_attrs} />
        }
        .into_any();
    }
    return view! { <input {..global_attrs_1} {..global_attrs_2} {..input_attrs} {..custom_attrs} /> }
    .into_any();
}
