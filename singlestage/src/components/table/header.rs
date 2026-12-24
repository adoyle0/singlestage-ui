use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// The table's header element.
#[component]
pub fn TableHeader(children: Children) -> impl IntoView {
    view! {
        <thead {..global_attrs_1} {..global_attrs_2}>
            {children()}
        </thead>
    }
}
