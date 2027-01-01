use crate::Separator;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Visually separates button group buttons.
#[component]
pub fn ButtonGroupSeparator(
    #[prop(optional)] children: Option<Children>,

    /// Specify the orientation of the separator
    /// Accepted values: `"vertical"` | `"horizontal"` (default)
    #[prop(optional, into)]
    orientation: MaybeProp<String>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    if let Some(children) = children {
        view! {
            <Separator
                class=format!(
                    "singlestage-button-group-separator {}",
                    class.get().unwrap_or_default(),
                )
                orientation

                {..global_attrs_1}
                {..global_attrs_2}
            >
                {children()}
            </Separator>
        }
        .into_any()
    } else {
        view! {
            <Separator
                class=format!(
                    "singlestage-button-group-separator {}",
                    class.get().unwrap_or_default(),
                )
                orientation

                {..global_attrs_1}
                {..global_attrs_2}
            />
        }
        .into_any()
    }
}
