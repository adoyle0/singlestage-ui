use crate::Separator;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Visually separates groups of menu items.
#[component]
pub fn ContextMenuSeparator(
    #[prop(optional)] children: Option<Children>,

    /// Specify the orientation of the separator
    /// Accepted values: `"vertical"` | `"horizontal"` (default)
    #[prop(optional, into)]
    orientation: MaybeProp<String>,
) -> impl IntoView {
    if let Some(children) = children {
        view! {
            <Separator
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
                orientation

                {..global_attrs_1}
                {..global_attrs_2}
            />
        }
        .into_any()
    }
}
