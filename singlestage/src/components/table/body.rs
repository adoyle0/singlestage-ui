use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The table's body element.
#[component]
pub fn TableBody(children: Children) -> impl IntoView {
    view! {
        <tbody {..global_attrs_1} {..global_attrs_2}>
            {children()}
        </tbody>
    }
}
