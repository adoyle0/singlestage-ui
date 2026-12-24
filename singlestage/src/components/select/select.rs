// TODO: Multi-select

#[cfg(feature = "field")]
use crate::FieldContext;

use super::SelectContext;
use crate::Reactive;
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays a list of options for the user to pick from—triggered by a button.
#[component]
pub fn Select(
    children: Children,

    /// Controls [autocomplete](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/autocomplete).
    #[prop(optional, into)]
    autocomplete: MaybeProp<String>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Set default selected value. Setting value overrides this setting.
    #[prop(optional, into)]
    default: MaybeProp<String>,
    /// Toggle whether or not the input is disabled.
    #[allow(unused)]
    #[prop(optional, into)]
    mut disabled: Reactive<bool>,
    /// Associate this element with a form element that may not be its parent by its `id`.
    #[prop(optional, into)]
    form: MaybeProp<String>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Toggle invalid appearance and behavior.
    #[allow(unused)]
    #[prop(optional, into)]
    mut invalid: Reactive<bool>,
    /// Name of this element. Submitted with the form as part of a name/value pair.
    #[prop(optional, into)]
    name: MaybeProp<String>,
    /// A reactive reference to a DOM node that can be used with the node_ref attribute.
    #[prop(optional, into)]
    node_ref: MaybeProp<NodeRef<leptos::html::Select>>,
    /// Sets a placeholder value displayed on initial load. Setting default will override this value.
    #[prop(optional, into)]
    placeholder: MaybeProp<String>,
    /// Set the size to render the element.
    #[prop(optional, into)]
    render_size: MaybeProp<String>,
    /// Toggle whether or not this element requires a value for form submission.
    #[allow(unused)]
    #[prop(optional, into)]
    mut required: Reactive<bool>,
    /// Set how many characters wide the field should be. Defaults to `20`.
    #[prop(optional, into)]
    size: MaybeProp<usize>,
    /// A reactive value coupled to the currently selected item's value.
    #[prop(optional, into)]
    value: Option<Reactive<String>>,
) -> impl IntoView {
    let select_ref = {
        if let Some(node_ref) = node_ref.get_untracked() {
            node_ref
        } else {
            NodeRef::<leptos::html::Select>::new()
        }
    };

    let value: Reactive<String> = value.unwrap_or(if let Some(default) = default.get_untracked() {
        Reactive::from(default)
    } else if placeholder.get_untracked().is_some() {
        Reactive::from("singlestage-select-placeholder".to_string())
    } else {
        Reactive::from("singlestage-select-value-not-set".to_string())
    });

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

    let context = SelectContext { value };

    let on_change = move |ev| value.set(event_target_value(&ev));

    let select_attrs = view! {
        <{..}
            autocomplete=move || autocomplete.get()
            disabled=move || disabled.get()
            form=move || form.get()
            name=move || name.get()
            required=move || required.get()
            prop:required=move || required.get()
            size=move || size.get()
        />
    };

    let input_id = uuid::Uuid::new_v4();

    view! {
        <div
            class=move || format!("singlestage-select-wrapper {}", class.get().unwrap_or_default())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=context>
                <select
                    aria_describedby=move || {
                        #[cfg(feature = "field")]
                        if let Some(field) = use_context::<FieldContext>() {
                            let description_id = field.description_id.get();
                            if !description_id.is_empty() {
                                return Some(description_id);
                            }
                        }
                        if false { return Some("".to_string()) } else { return None }
                    }
                    aria_invalid=move || {
                        match invalid.get() {
                            true => Some("true"),
                            _ => None,
                        }
                    }
                    aria_labelledby=move || {
                        #[cfg(feature = "field")]
                        if let Some(field) = use_context::<FieldContext>() {
                            return Some(field.label_id.get());
                        }
                        if false { return Some("".to_string()) } else { return None }
                    }
                    class=move || {
                        format!(
                            "singlestage-select{}{}",
                            match render_size.get().unwrap_or_default().as_str() {
                                "sm" | "small" => " singlestage-select-size-sm",
                                _ => "",
                            },
                            match value.get().as_str() {
                                "singlestage-select-placeholder" => {
                                    " singlestage-select-placeholder"
                                }
                                _ => "",
                            },
                        )
                    }
                    disabled=move || disabled.get()
                    prop:disabled=move || disabled.get()
                    node_ref=select_ref
                    on:change=on_change
                    id=move || {
                        #[cfg(feature = "field")]
                        if let Some(field) = use_context::<FieldContext>() {
                            if let Some(id) = id.get_untracked() {
                                field.input_id.set(id.clone());
                                return Some(id);
                                field.input_id.set(input_id.to_string());
                                return Some(input_id.to_string());
                            }
                        }
                        return id.get_untracked();
                    }
                    prop:value=move || {
                        if value.get().as_str() == "singlestage-select-value-not-set" {
                            None
                        } else {
                            Some(value.get())
                        }
                    }

                    {..select_attrs}
                >
                    <Show when=move || placeholder.get().is_some()>
                        <option value="singlestage-select-placeholder" disabled hidden selected>
                            {move || placeholder.get()}
                        </option>
                    </Show>
                    {children()}
                </select>
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    width="24"
                    height="24"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    class="singlestage-select-icon"
                >
                    <path d="m6 9 6 6 6-6" />
                </svg>
            </Provider>
        </div>
    }
}
