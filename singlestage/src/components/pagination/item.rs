use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, li)]
/// Contains a single pagination item
#[component]
pub fn PaginationItem(children: Children) -> impl IntoView {
    view! {
        <li

            {..li_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </li>
    }
}
