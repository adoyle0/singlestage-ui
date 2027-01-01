#[cfg(feature = "item")]
use crate::ItemContext;

use crate::primitives::*;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Visually or semantically separates content.
#[component]
pub fn Separator(
    #[prop(optional)] children: Option<Children>,

    /// Specify the orientation of the separator
    /// Accepted values: `"vertical"` | `"horizontal"` (default)
    #[prop(optional, into)]
    orientation: MaybeProp<String>,

    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div
            class=move || {
                format!(
                    "singlestage-separator {} {}",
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
