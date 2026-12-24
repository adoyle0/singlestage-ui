#[cfg(feature = "field")]
use crate::{
    FieldContext,
    primitives::{LabelPrimitive, LabelPrimitiveType},
};

#[cfg(feature = "radio")]
use crate::primitives::RadioGroupContext;

use crate::{Reactive, primitives::CheckboxGroupContext};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[derive(Clone, Copy)]
pub enum CheckboxPrimitiveType {
    Checkbox,
    #[cfg(feature = "switch")]
    Switch,
    #[cfg(feature = "radio")]
    Radio,
}

#[attrs(global)]
#[component]
pub fn CheckboxPrimitive(
    primitive_type: CheckboxPrimitiveType,

    #[prop(optional)] children: Option<Children>,

    /// Whether the input is invalid
    #[prop(optional, into)]
    mut invalid: Reactive<bool>,
    /// Set the size to render the Switch
    #[allow(unused)]
    #[prop(optional, into)]
    size: MaybeProp<String>,

    /// Reactive signal coupled to the checkbox's checked value.
    #[prop(optional, into)]
    checked: Reactive<bool>,
    /// Associate this element with a form element that may not be its parent by its `id`.
    #[prop(optional, into)]
    form: MaybeProp<String>,
    /// Name of this element. Submitted with the form as part of a name/value pair.
    #[prop(optional, into)]
    name: MaybeProp<String>,
    /// Toggle whether or not the user can modify the value of this element.
    #[prop(optional, into)]
    readonly: MaybeProp<bool>,
    /// Toggle whether or not this element requires a value for form submission.
    #[allow(unused)]
    #[prop(optional, into)]
    mut required: Reactive<bool>,
    /// Whether the form control is disabled
    #[prop(optional, into)]
    mut disabled: Reactive<bool>,
    /// The value of the control. When specified in the HTML, corresponds to the initial value
    #[prop(optional, into)]
    value: MaybeProp<String>,

    /// A reactive reference to a DOM node that can be used with the node_ref attribute.
    #[prop(into)]
    node_ref: MaybeProp<NodeRef<leptos::html::Input>>,
    #[prop(optional, into)] class: MaybeProp<String>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
) -> impl IntoView {
    let input_ref = {
        if let Some(node_ref) = node_ref.get_untracked() {
            node_ref
        } else {
            NodeRef::<leptos::html::Input>::new()
        }
    };

    let update_checked = move || {
        if let Some(value) = value.get() {
            match primitive_type {
                CheckboxPrimitiveType::Checkbox => {
                    if let Some(checkbox_group) = use_context::<CheckboxGroupContext>() {
                        let is_checked = checkbox_group.value.get().contains(&value);
                        checked.set(is_checked);
                        is_checked
                    } else {
                        checked.get()
                    }
                }
                #[cfg(feature = "switch")]
                CheckboxPrimitiveType::Switch => {
                    if let Some(checkbox_group) = use_context::<CheckboxGroupContext>() {
                        let is_checked = checkbox_group.value.get().contains(&value);
                        checked.set(is_checked);
                        is_checked
                    } else {
                        checked.get()
                    }
                }
                #[cfg(feature = "radio")]
                CheckboxPrimitiveType::Radio => {
                    if let Some(radio_group) = use_context::<RadioGroupContext>() {
                        let is_checked = radio_group.value.get() == value;
                        checked.set(is_checked);
                        is_checked
                    } else {
                        checked.get()
                    }
                }
            }
        } else {
            checked.get()
        }
    };

    // Inherit state from parent context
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
    #[cfg(feature = "field")]
    if let Some(field) = use_context::<FieldContext>() {
        disabled = field.disabled;
        invalid = field.invalid;
        required = field.required;
    }

    let on_change = move |ev| {
        let input_checked = event_target_checked(&ev);

        checked.set(input_checked);

        match primitive_type {
            CheckboxPrimitiveType::Checkbox => {
                if let Some(input_value) = value.get_untracked()
                    && let Some(checkbox_group) = use_context::<CheckboxGroupContext>()
                {
                    match input_checked {
                        true => checkbox_group.value.update(|group_value| {
                            group_value.push(input_value);
                        }),
                        false => checkbox_group.value.update(|group_value| {
                            if let Some(index) =
                                group_value.iter().position(|el| *el == input_value)
                            {
                                group_value.swap_remove(index);
                            }
                        }),
                    }
                }
            }
            #[cfg(feature = "switch")]
            CheckboxPrimitiveType::Switch => {
                if let Some(input_value) = value.get_untracked()
                    && let Some(checkbox_group) = use_context::<CheckboxGroupContext>()
                {
                    match input_checked {
                        true => checkbox_group.value.update(|group_value| {
                            group_value.push(input_value);
                        }),
                        false => checkbox_group.value.update(|group_value| {
                            if let Some(index) =
                                group_value.iter().position(|el| *el == input_value)
                            {
                                group_value.swap_remove(index);
                            }
                        }),
                    }
                }
            }
            #[cfg(feature = "radio")]
            CheckboxPrimitiveType::Radio => {
                if let Some(radio_group) = use_context::<RadioGroupContext>() {
                    radio_group.value.set(event_target_value(&ev));
                }
            }
        }
    };

    let has_children = children.is_some();
    let input_id: Option<String> = {
        let uuid = uuid::Uuid::new_v4();

        #[cfg(feature = "field")]
        if let Some(field) = use_context::<FieldContext>() {
            if let Some(id) = id.get_untracked() {
                field.input_id.set(id.clone());
                Some(id)
            } else {
                field.input_id.set(uuid.to_string());
                Some(uuid.to_string())
            }
        } else {
            None
        }
        #[cfg(not(feature = "field"))]
        if let Some(id) = id.get_untracked() {
            Some(id)
        } else if has_children {
            Some(uuid.to_string())
        } else {
            None
        }
    };
    let label_id = uuid::Uuid::new_v4();

    let input_attrs = view! {
        <{..}
            aria_checked=move || { if update_checked() { Some("true") } else { None } }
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
            aria_disabled=move || { if disabled.get() { Some("true") } else { None } }
            aria_invalid=move || { if invalid.get() { Some("true") } else { None } }
            aria_labelledby=move || {
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>() {
                    return Some(field.label_id.get());
                }
                if has_children { return Some(label_id.to_string()) } else { return None }
            }
            checked=update_checked
            prop:checked=update_checked
            class=move || {
                format!(
                    "{} {}",
                    match primitive_type {
                        CheckboxPrimitiveType::Checkbox => {
                            if class
                                .get()
                                .unwrap_or_default()
                                .contains("singlestage-dropdown-menu-checkbox-item")
                            {
                                "".to_owned()
                            } else {
                                "singlestage-checkbox".to_owned()
                            }
                        }
                        #[cfg(feature = "switch")]
                        CheckboxPrimitiveType::Switch => {
                            format!(
                                "singlestage-switch {}",
                                match size.get().unwrap_or_default().as_str() {
                                    "small" | "sm" => "singlestage-switch-size-sm",
                                    _ => "singlestage-switch-size-default",
                                },
                            )
                        }
                        #[cfg(feature = "radio")]
                        CheckboxPrimitiveType::Radio => {
                            if class
                                .get()
                                .unwrap_or_default()
                                .contains("singlestage-dropdown-menu-radio-item")
                            {
                                "".to_owned()
                            } else {
                                "singlestage-radio-group-item".to_owned()
                            }
                        }
                    },
                    class.get().unwrap_or_default(),
                )
            }
            disabled=move || disabled.get()
            prop:disabled=move || disabled.get()
            form=move || form.get()
            id=input_id.clone()
            name=move || {
                if let Some(name) = name.get() {
                    Some(name)
                } else {
                    match primitive_type {
                        CheckboxPrimitiveType::Checkbox => {
                            if let Some(checkbox_group) = use_context::<CheckboxGroupContext>() {
                                Some(format!("{}[]", checkbox_group.name.clone()))
                            } else {
                                None
                            }
                        }
                        #[cfg(feature = "switch")]
                        CheckboxPrimitiveType::Switch => {
                            if let Some(checkbox_group) = use_context::<CheckboxGroupContext>() {
                                Some(format!("{}[]", checkbox_group.name.clone()))
                            } else {
                                None
                            }
                        }
                        #[cfg(feature = "radio")]
                        CheckboxPrimitiveType::Radio => {
                            if let Some(radio_group) = use_context::<RadioGroupContext>() {
                                Some(radio_group.name.clone())
                            } else {
                                None
                            }
                        }
                    }
                }
            }
            node_ref=input_ref
            on:change=on_change
            readonly=move || readonly.get()
            required=move || required.get()
            prop:required=move || required.get()
            role=match primitive_type {
                #[cfg(feature = "switch")]
                CheckboxPrimitiveType::Switch => Some("switch"),
                _ => if false { Some("") } else { None }
            }
            type=match primitive_type {
                #[cfg(feature = "radio")]
                CheckboxPrimitiveType::Radio => "radio",
                _ => "checkbox",
            }
            value=move || value.get()
            prop:value=move || value.get()
        />
    };

    #[allow(unused)]
    if let Some(children) = children {
        #[cfg(feature = "field")]
        if let Some(_field) = use_context::<FieldContext>() {
            return view! {
                <input

                    {..global_attrs_1}
                    {..global_attrs_2}
                    {..input_attrs}
                />
                <LabelPrimitive
                    primitive_type=LabelPrimitiveType::FieldLabel

                    class
                    disabled
                    id=label_id.to_string()
                    invalid
                    label_for=input_id
                >
                    {children()}
                </LabelPrimitive>
            }
            .into_any();
        } else {
            return view! {
                <LabelPrimitive
                    primitive_type=LabelPrimitiveType::Label

                    class
                    disabled
                    id=label_id.to_string()
                    invalid
                    label_for=input_id
                >
                    <input

                        {..input_attrs}
                        {..global_attrs_1}
                        {..global_attrs_2}
                    />
                    {children()}
                </LabelPrimitive>
            }
            .into_any();
        }
    }
    return view! {
        <input

            {..input_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        />
    }
    .into_any();
}
