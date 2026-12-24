use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the contents of a scroll area.
#[component]
pub fn ScrollArea(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// A reactive reference to a DOM node that can be used with the node_ref attribute.
    #[prop(optional, into)]
    node_ref: MaybeProp<NodeRef<leptos::html::Div>>,
    /// Sets the scrolling direction.
    ///
    /// Accepted values: "vertical" | "horizontal". Defaults to "vertical".
    #[prop(optional, into)]
    orientation: MaybeProp<String>,
) -> impl IntoView {
    let node_ref = {
        if let Some(node_ref) = node_ref.get_untracked() {
            node_ref
        } else {
            NodeRef::<leptos::html::Div>::new()
        }
    };

    view! {
        <div
            node_ref=node_ref
            class=move || {
                format!(
                    "singlestage-scrollbar singlestage-scroll-area {} {}",
                    match orientation.get().unwrap_or_default().as_str() {
                        "horizontal" => "singlestage-scroll-area-horizontal",
                        _ => "singlestage-scroll-area-vertical",
                    },
                    class.get().unwrap_or_default(),
                )
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </div>
    }
}
