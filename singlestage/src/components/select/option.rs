use super::SelectContext;
use crate::Reactive;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains an item with a value to be selected.
#[component]
pub fn SelectOption(
    children: Children,

    /// Set whether or not this item appears disabled and is checkable.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// Set a label describing the meaning of this item.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// Set if this item is initially selected.
    #[prop(optional, into)]
    selected: Reactive<bool>,
    /// Set the value of this item to be submitted with form data.
    #[prop(optional, into)]
    value: MaybeProp<String>,
) -> impl IntoView {
    let select_context = expect_context::<SelectContext>();

    if let Some(value) = value.get_untracked() {
        selected.set(value == select_context.value.get_untracked())
    };

    Effect::new(move || {
        if let Some(value) = value.get() {
            selected.set(value == select_context.value.get())
        }
    });

    view! {
        <option
            disabled=move || disabled.get()
            label=move || label.get()
            selected=move || selected.get()
            value=move || value.get()

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </option>
    }
}
