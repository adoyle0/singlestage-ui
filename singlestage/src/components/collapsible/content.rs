use crate::{CollapsibleContext, primitives::*};
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the content of a collapsible menu.
#[component]
pub fn CollapsibleContent(children: Children) -> impl IntoView {
    let collapsible = expect_context::<CollapsibleContext>();

    view! {
        <section
            style:display=move || match collapsible.open.get() {
                true => None,
                false => Some("none"),
            }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </section>
    }
}
