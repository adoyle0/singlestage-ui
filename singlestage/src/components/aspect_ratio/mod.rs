use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Displays content within a desired aspect ratio.
#[component]
pub fn AspectRatio(
    children: Children,

    /// The aspect ratio to use to display the child element. Can be a decimal or a formula.
    ///
    /// See https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/aspect-ratio
    #[prop(optional, into)]
    ratio: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            style:position="relative"
            style:aspect-ratio=move || ratio.get().unwrap_or("1".to_string())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
