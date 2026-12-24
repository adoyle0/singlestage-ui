use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The table's caption element.
#[component]
pub fn TableCaption(children: Children) -> impl IntoView {
    view! {
        <caption {..global_attrs_1} {..global_attrs_2}>
            {children()}
        </caption>
    }
}
