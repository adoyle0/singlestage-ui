#[cfg(feature = "field")]
use crate::FieldContext;
#[cfg(feature = "input_group")]
use crate::InputGroupContext;

use crate::{Reactive, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays a form textarea.
#[component]
pub fn Textarea(
    #[prop(optional)] children: Option<Children>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Sets the default value of the element. Setting `value` sets this once at page load.
    /// Use this for subsequent updates.
    #[prop(optional, into)]
    default: MaybeProp<String>,
    /// Toggle whether or not the input is disabled.
    #[allow(unused)]
    #[prop(optional, into)]
    mut disabled: Reactive<bool>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// Toggle invalid appearance.
    #[allow(unused)]
    #[prop(optional, into)]
    mut invalid: Reactive<bool>,
    /// A reactive reference to a DOM node that can be used with the node_ref attribute.
    #[prop(optional, into)]
    node_ref: MaybeProp<NodeRef<leptos::html::Textarea>>,
    /// Reactive signal coupled to the value of the textarea.
    #[prop(optional, into)]
    value: Reactive<String>,

    // TEXTAREA ATTRIBUTES
    //
    /// Controls [autocomplete](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/autocomplete).
    ///
    /// Works with `color`, `date`, `datetime-local`, `email`, `hidden`, `month`, `number`,
    /// `password`, `range`, `search`, `tel`, `text`, `time`, `url`, and `week`.
    #[prop(optional, into)]
    autocomplete: MaybeProp<String>,
    /// Set the width of the `<textarea>`. Must be positive. The default value is `20`.
    #[prop(optional, into)]
    cols: MaybeProp<usize>,
    /// Submits the user's text directionality (`ltr`, `rtl`) set by the browser along with the
    /// regular form data.
    #[prop(optional, into)]
    dirname: MaybeProp<String>,
    /// Associate this element with a form element that may not be its parent by its `id`.
    #[prop(optional, into)]
    form: MaybeProp<String>,
    /// Set the maximum length of accepted input.
    #[prop(optional, into)]
    maxlength: MaybeProp<usize>,
    /// Set the minimum length of accepted input.
    #[prop(optional, into)]
    minlength: MaybeProp<usize>,
    /// Name of this element. Submitted with the form as part of a name/value pair.
    #[prop(optional, into)]
    name: MaybeProp<String>,
    /// Text that shows while there is no value set. Carriage returns and line-feeds are treated as
    /// line breaks.
    #[prop(optional, into)]
    placeholder: MaybeProp<String>,
    /// Toggle whether or not the user can modify the value of this element.
    #[prop(optional, into)]
    readonly: MaybeProp<bool>,
    /// Set whether this element requires a value for form submission
    #[allow(unused)]
    #[prop(optional, into)]
    mut required: Reactive<bool>,
    /// The number of visible text lines. Must be positive. Default is 2.
    #[prop(optional, into)]
    rows: MaybeProp<usize>,
    /// How the control should wrap the value. NOTE: Not all values are standard across browsers.
    ///
    /// Accepted values: "hard" | "soft" | "off".
    #[prop(optional, into)]
    wrap: MaybeProp<String>,
) -> impl IntoView {
    let textarea_ref = {
        if let Some(node_ref) = node_ref.get_untracked() {
            node_ref
        } else {
            NodeRef::<leptos::html::Textarea>::new()
        }
    };

    Effect::new(move || {
        if let Some(val) = default.get()
            && let Some(input) = textarea_ref.get()
        {
            let _ = input.set_default_value(&val);

            value.set(val);
        }
    });

    #[cfg(feature = "field")]
    if let Some(field) = use_context::<FieldContext>() {
        disabled = field.disabled;
        invalid = field.invalid;
        required = field.required;
    }

    let on_input = move |ev| {
        value.set(event_target_value(&ev));
    };

    let input_id = uuid::Uuid::new_v4();
    let label_id = uuid::Uuid::new_v4();

    let has_children: bool = children.is_some();

    #[cfg(feature = "field")]
    let in_field: bool = use_context::<FieldContext>().is_some();
    #[cfg(not(feature = "field"))]
    let in_field: bool = false;

    #[cfg(feature = "input_group")]
    let in_input_group: bool = use_context::<InputGroupContext>().is_some();
    #[cfg(not(feature = "input_group"))]
    let in_input_group: bool = false;

    let textarea_attrs = view! {
        <{..}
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
                if has_children {
                    return Some(label_id.to_string());
                } else {
                    return None;
                }
            }
            autocomplete=move || autocomplete.get()
            cols=move || cols.get()
            class=move || {
                format!(
                    "singlestage-textarea{} {}",
                    if in_input_group {
                        " singlestage-input-group-textarea singlestage-input-group-control"
                    } else {
                        ""
                    },
                    class.get().unwrap_or_default(),
                )
            }
            dirname=move || dirname.get()
            disabled=move || disabled.get()
            prop:disabled=move || disabled.get()
            form=move || form.get()
            id={move || {
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>() {
                    if let Some(id) = id.get_untracked() {
                        field.input_id.set(id.clone());
                        return Some(id);
                    } else {
                        field.input_id.set(input_id.to_string());
                        return Some(input_id.to_string());
                    }
                }
                if let Some(id) = id.get_untracked() {
                    return Some(id);
                }
                if has_children { return Some(input_id.to_string()) } else { return None }
            }}
            maxlength=move || maxlength.get()
            minlength=move || minlength.get()
            name=move || name.get()
            node_ref=textarea_ref
            on:input=on_input
            placeholder=move || placeholder.get()
            readonly=move || readonly.get()
            required=move || required.get()
            prop:required=move || required.get()
            rows=move || rows.get()
            prop:value=move || value.get()
            wrap=move || wrap.get()
        />
    };

    #[cfg(feature = "label")]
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
                <textarea {..global_attrs_1} {..global_attrs_2} {..textarea_attrs}>
                    {default.get_untracked().unwrap_or(value.get_untracked())}
                </textarea>
            }
            .into_any();
        }
        return view! {
            <LabelPrimitive
                primitive_type=LabelPrimitiveType::Label

                class=format!(
                    "singlestage-textarea-label {}",
                    class.get_untracked().unwrap_or_default(),
                )
                disabled
                id=label_id.to_string()
                invalid
                label_for=id.get_untracked().unwrap_or(input_id.to_string())
            >
                {children()}
            </LabelPrimitive>
            <textarea {..global_attrs_1} {..global_attrs_2} {..textarea_attrs}>
                {default.get_untracked().unwrap_or(value.get_untracked())}
            </textarea>
        }
        .into_any();
    }
    return view! {
        <textarea

            {..textarea_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {default.get_untracked().unwrap_or(value.get_untracked())}
        </textarea>
    }
    .into_any();
}
