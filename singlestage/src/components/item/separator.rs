use crate::Separator;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Visual divider to separate sections inside an Item. Accepts optional inline content.
#[component]
pub fn ItemSeparator(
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
        <div
            class=move || {
                format!(
                    "singlestage-separator singlestage-item-separator {} {}",
                    match orientation.get().unwrap_or_default().as_str() {
                        "vertical" => "singlestage-separator-vertical",
                        _ => "singlestage-separator-horizontal",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        ></div>
        {children.map(|c| c())}
    }
}
