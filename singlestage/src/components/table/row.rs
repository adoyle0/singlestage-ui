use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A table row element.
#[component]
pub fn TableRow(children: Children) -> impl IntoView {
    view! {
        <tr {..global_attrs_1} {..global_attrs_2}>
            {children()}
        </tr>
    }
}
