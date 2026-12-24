use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains description text for an Item.
#[component]
pub fn ItemDescription(
    children: Children,

    /// This component will render without styling
    #[prop(optional, into)]
    as_child: MaybeProp<bool>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    if as_child.get().unwrap_or_default() {
        view! {
            <div
                class=move || {
                    format!("singlestage-item-description {}", class.get().unwrap_or_default())
                }

                {..global_attrs_1}
                {..global_attrs_2}
            >
                {children()}
            </div>
        }
        .into_any()
    } else {
        view! {
            <p
                class=move || {
                    format!("singlestage-item-description {}", class.get().unwrap_or_default())
                }

                {..global_attrs_1}
                {..global_attrs_2}
            >
                {children()}
            </p>
        }
        .into_any()
    }
}
