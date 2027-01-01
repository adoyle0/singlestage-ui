use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Use to show a placeholder while content is loading.
#[component]
pub fn Skeleton(
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || { format!("singlestage-skeleton {}", class.get().unwrap_or_default()) }

            {..global_attrs_1}
            {..global_attrs_2}
        ></div>
    }
}
