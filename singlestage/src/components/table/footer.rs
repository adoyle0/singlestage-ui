use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The table's footer element.
#[component]
pub fn TableFooter(children: Children) -> impl IntoView {
    view! {
        <tfoot {..global_attrs_1} {..global_attrs_2}>
            {children()}
        </tfoot>
    }
}
