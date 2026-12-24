use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, th)]
/// A table head element.
#[component]
pub fn TableHead(children: Children) -> impl IntoView {
    view! {
        <th {..global_attrs_1} {..global_attrs_2} {..th_attrs}>
            {children()}
        </th>
    }
}
