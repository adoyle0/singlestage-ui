#[cfg(feature = "field")]
use crate::FieldContext;

#[cfg(feature = "label")]
use crate::Label;

use crate::Reactive;
use leptos::prelude::*;
use singlestage_macro::attrs;

// TODO: figure this out
//
// HTML5 doesn't support multiple thumb sliders without some trickery.
//
// The options are:
// 1. Wait for support
// 2. Do trickery in the `Slider` component, but that means the slider can't be a regular HTML
//    input and may break accessibility and cause other problems
// 3. Have two slider components, like `Slider` and `RangeSlider`. That way the non-standard
//    behavior is opt-in
// 4. Do something like `<Slider multiple=true />` and conditionally render the output which is
//    basically the same as #3 but handling props might get interesting
//
// `Reactive` is already set up to handle the different value type conversions but for now I'm just
// going to skip multiple thumb support and comment out the `Reactive` code for now
//
// Another issue to be solved is in the case of a single thumb `Slider` sharing a `value` signal with
// some other component, say a `Progress`, which "should work":
// ```rs
// let value = RwSignal::new(1);
//
// view!{
//     <Progress value />
//     <Slider value />
// }
// ```
// This won't compile. #3 is probably the right solution, or something else

#[attrs(global)]
/// A simple component containing all parts of a slider.
#[component]
pub fn Slider(
    #[prop(optional)] children: Option<Children>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Sets the default value of the element. Setting `value` sets this once at page load.
    /// Use this for subsequent updates.
    #[prop(optional, into)]
    default: MaybeProp<f64>,
    /// The `id` global attribute defines a unique identifier (ID) which must be unique in the whole document.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// A reactive reference to a DOM node that can be used with the node_ref attribute.
    #[prop(optional, into)]
    node_ref: MaybeProp<NodeRef<leptos::html::Input>>,
    /// Set the orientation to render the slider.
    ///
    /// Accepted values: "horizontal" (default) | "vertical"
    #[prop(optional, into)]
    orientation: MaybeProp<String>,
    /// The reactive value signal of this input. Also sets the initial `default` value, but doesn't
    /// update it.
    #[prop(optional, into)]
    value: Reactive<f64>,

    // RANGE ATTRIBUTES
    //
    /// Controls [autocomplete](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/autocomplete).
    ///
    /// Works with `color`, `date`, `datetime-local`, `email`, `hidden`, `month`, `number`,
    /// `password`, `range`, `search`, `tel`, `text`, `time`, `url`, and `week`.
    #[prop(optional, into)]
    autocomplete: MaybeProp<String>,
    /// Toggle whether or not the input is disabled.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// Associate this element with a form element that may not be its parent by its `id`.
    #[prop(optional, into)]
    form: MaybeProp<String>,
    /// Link this input with a `<datalist>` element for value suggestions with its `id`.
    #[prop(optional, into)]
    list: MaybeProp<String>,
    /// The greatest value in the range of permitted values.
    #[prop(optional, into, default = Reactive::from(100.))]
    max: Reactive<f64>,
    /// The lowest value in the range of permitted values.
    #[prop(optional, into)]
    min: Reactive<f64>,
    /// Name of this element. Submitted with the form as part of a name/value pair.
    #[prop(optional, into)]
    name: MaybeProp<String>,
    /// Define the granularity of expected input value.
    #[prop(optional, into, default = Reactive::from(1.))]
    step: Reactive<f64>,
) -> impl IntoView {
    let slider_ref = {
        if let Some(node_ref) = node_ref.get_untracked() {
            node_ref
        } else {
            NodeRef::<leptos::html::Input>::new()
        }
    };

    let slider_value = RwSignal::new({
        let init_value = {
            if let Some(default_value) = default.get_untracked() {
                value.set(default_value);
                default_value
            } else {
                value.get_untracked()
            }
        };

        if let Some(slider) = slider_ref.get_untracked() {
            slider.set_value_as_number(init_value);
        };

        let max = max.get_untracked();
        let min = min.get_untracked();

        let percent = if max == min {
            0.
        } else {
            ((init_value - min) / (max - min)) * 100.
        };

        format!("{}%", percent)
    });

    // On default
    Effect::new(move || {
        if let Some(slider) = slider_ref.get()
            && let Some(default_value) = default.get()
        {
            slider.set_default_value(&default_value.to_string());
        }
    });

    // On disabled
    Effect::new(move || {
        if let Some(slider) = slider_ref.get() {
            slider.set_disabled(disabled.get());
        }
    });

    // Update slider track
    Effect::new(move || {
        let percent: f64 = if max.get() == min.get() {
            0.
        } else {
            ((value.get() - min.get()) / (max.get() - min.get())) * 100.
        };
        slider_value.set(format!("{}%", percent));
    });

    let on_input = move |ev| {
        let target_value = event_target_value(&ev);
        if let Ok(mut current_value) = target_value.parse::<f64>() {
            let min = min.get_untracked();
            let max = max.get_untracked();

            if current_value < min {
                current_value = min
            };

            if current_value > max {
                current_value = max
            };

            value.set(current_value);
        }
    };

    let input_id = uuid::Uuid::new_v4();
    let label_id = uuid::Uuid::new_v4();
    let has_children = children.is_some();

    let custom_attrs = view! {
        <{..}
            aria_describedby=move || {
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>() {
                    let description_id = field.description_id.get();
                    if !description_id.is_empty() { return Some(description_id) }
                }
                if false {return Some("".to_string())} else {return None}
            }
            aria_disabled=move || {
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>() && field.disabled.get() {
                    return Some("true".to_string())
                }
                if disabled.get() {
                    return Some("true".to_string())
                } else {
                    return None
                }
            }
            aria_invalid=move || {
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>() && field.invalid.get() {
                    return Some("true".to_string())
                }
               if false {return Some("".to_string())}
                else {
                    return None
                }
            }
            aria_labelledby=move || {
                #[cfg(feature = "field")]
                if let Some(field) = use_context::<FieldContext>() {
                    return Some(field.label_id.get())
                }
                if has_children {
                    return Some(label_id.to_string())
                } else {
                    return None
                }
            }
            autocomplete=move || autocomplete.get()
            class=move || format!("singlestage-slider{} {}",
                match orientation.get().unwrap_or_default().as_str() {
                    "vertical" => " singlestage-slider-vertical",
                    _ => " singlestage-slider-horizontal",
                },
                class.get().unwrap_or_default())
            disabled=disabled.get_untracked()
            form=move || form.get()
            id={ move || {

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
                return Some(id)
            }
                if has_children { return Some(input_id.to_string()) } else { return None }
            }
                }
            list=move || list.get()
            name=move || name.get()
            max=move || max.get()
            min=move || min.get()
            node_ref=slider_ref
            on:input=on_input
            prop:value=move || value.get()
            step=move || step.get()
            style:--slider-value=move || slider_value.get()
            type="range"
            value=default.get_untracked().unwrap_or(value.get_untracked())
        />
    };

    if let Some(children) = children {
        #[cfg(feature = "label")]
        return view! {
            <Label
                class
                disabled
                id=label_id.to_string()
                label_for=id.get_untracked().unwrap_or(input_id.to_string())
            >
                {children()}
            </Label>
            <input

                {..global_attrs_1}
                {..global_attrs_2}
                {..custom_attrs}
            />
        }
        .into_any();
    }
    return view! {
        <input

            {..global_attrs_1}
            {..global_attrs_2}
            {..custom_attrs}
        />
    }
    .into_any();
}
