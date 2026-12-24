use crate::Reactive;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.
#[component]
pub fn Progress(
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// The value that represents 100%, or full.
    #[prop(optional, into, default = Reactive::from(100.))]
    max: Reactive<f64>,
    /// The current progress value to be rendered.
    #[prop(optional, into)]
    value: Reactive<f64>,
) -> impl IntoView {
    view! {
        <progress
            class=move || format!("singlestage-progress {}", class.get().unwrap_or_default())
            max=move || max.get()
            value=move || value.get()

            {..global_attrs_1}
            {..global_attrs_2}
        />
    }
}
