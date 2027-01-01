use crate::Separator;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Visually separates groups of menu items.
#[component]
pub fn DropdownMenuSeparator(
    #[prop(optional)] children: Option<Children>,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Specify the orientation of the separator
    /// Accepted values: `"vertical"` | `"horizontal"` (default)
    #[prop(optional, into)]
    orientation: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <hr
            class=move || {
                format!("singlestage-dropdown-menu-separator {}", class.get().unwrap_or_default())
            }
            role="separator"

            {..global_attrs_1}
            {..global_attrs_2}
        />
        {children.map(|c| c())}
    }
}
