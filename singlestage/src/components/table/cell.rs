use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, td)]
/// A table cell element.
#[component]
pub fn TableCell(children: Children) -> impl IntoView {
    view! {
        <td {..td_attrs} {..global_attrs_1} {..global_attrs_2}>
            {children()}
        </td>
    }
}
