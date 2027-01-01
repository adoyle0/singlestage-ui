#[cfg(feature = "field")]
use crate::FieldContext;

use crate::Reactive;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, button)]
/// A two-state button that toggles between on and off.
#[component]
pub fn Toggle(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The `disabled` attribute indicates whether the element is disabled.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// Reactive signal coupled to the toggle's pressed state.
    #[prop(optional, into)]
    pressed: Reactive<bool>,
    /// The size of the toggle. Leave this empty for the default size.
    /// Sizes: sm / small | lg / large
    #[prop(optional, into)]
    size: MaybeProp<String>,
    /// The display variant of the toggle. Leave this empty for the default variant.
    /// Variants: outline
    #[prop(optional, into)]
    variant: MaybeProp<String>,

    // ARIA ATTRIBUTES
    //
    /// Defines an accessible string value that can be used to name an element.
    #[prop(optional, into)]
    aria_label: MaybeProp<String>,
) -> impl IntoView {
    let update_disabled = move || {
        #[cfg(feature = "field")]
        if let Some(field) = use_context::<FieldContext>() {
            let is_disabled = field.disabled.get();
            disabled.set(is_disabled);
            return is_disabled;
        }
        return disabled.get();
    };

    view! {
        <button
            aria_disabled=move || if update_disabled() { Some("true") } else { None }
            aria_label=move || aria_label.get()
            aria_pressed=move || if pressed.get() { Some("true") } else { None }
            class=move || {
                format!(
                    "singlestage-toggle {} {} {}",
                    match variant.get().unwrap_or_default().as_str() {
                        "outline" => "singlestage-toggle-variant-outline",
                        _ => "singlestage-toggle-variant-default",
                    },
                    match size.get().unwrap_or_default().as_str() {
                        "sm" | "small" => "singlestage-toggle-size-sm",
                        "lg" | "large" => "singlestage-toggle-size-lg",
                        _ => "singlestage-toggle-size-default",
                    },
                    class.get().unwrap_or_default(),
                )
            }
            disabled=update_disabled
            prop:disabled=update_disabled
            on:click=move |_| pressed.set(!pressed.get_untracked())
            type="button"

            {..button_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </button>
    }
}
