use crate::Link;

use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, a)]
/// A pagination link
#[component]
pub fn PaginationLink(
    children: Children,

    /// Toggle whether or not this button should render with active styling
    #[prop(optional, into)]
    active: MaybeProp<bool>,
    #[prop(optional, into)] size: MaybeProp<String>,

    // Aria ATTRIBUTES
    //
    #[prop(optional, into)] aria_label: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <Link
            aria_current=if active.get_untracked().unwrap_or_default() {
                Some("page".to_string())
            } else {
                None
            }
            aria_label=aria_label.get_untracked()
            render_as="button"
            size=size.get().unwrap_or("icon".to_string())
            variant=if active.get_untracked().unwrap_or_default() { "outline" } else { "ghost" }

            {..a_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </Link>
    }
}
