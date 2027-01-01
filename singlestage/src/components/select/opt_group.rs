use crate::Reactive;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains a group of items for the Select.
#[component]
pub fn SelectOptGroup(
    children: Children,

    /// Set whether or not the items in the group are appear as disabled and can be selected.
    #[prop(optional, into)]
    disabled: Reactive<bool>,
    /// Label this group of content.
    #[prop(optional, into)]
    label: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <optgroup
            disabled=move || disabled.get()
            label=move || label.get()

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </optgroup>
    }
}
