use crate::Separator;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Visual divider to separate sections inside a FieldSet. Accepts optional inline content.
#[component]
pub fn FieldSeparator(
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
        <div class="singlestage-field-separator">
            {if let Some(children) = children {
                view! {
                    <Separator
                        class="singlestage-field-separator-inner"
                        orientation

                        {..global_attrs_1}
                        {..global_attrs_2}
                    >
                        <span class=format!(
                            "singlestage-field-separator-content {}",
                            class.get().unwrap_or_default(),
                        )>{children()}</span>
                    </Separator>
                }
                    .into_any()
            } else {

                view! {
                    <Separator
                        class=format!(
                            "singlestage-field-separator-inner {}",
                            class.get().unwrap_or_default(),
                        )

                        orientation

                        {..global_attrs_1}
                        {..global_attrs_2}
                    />
                }
                    .into_any()
            }}
        </div>
    }
}
