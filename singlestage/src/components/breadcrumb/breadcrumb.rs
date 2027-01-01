use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains all the items of the breadcrumb component.
#[component]
pub fn Breadcrumb(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <nav
            aria_label="breadcrumb"
            class=move || { format!("singlestage-breadcrumb {}", class.get().unwrap_or_default()) }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </nav>
    }
}
