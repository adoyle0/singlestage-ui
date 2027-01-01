use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains card footer content.
#[component]
pub fn CardFooter(
    children: Children,

    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <footer
            class=move || { format!("singlestage-card-footer {}", class.get().unwrap_or_default()) }

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </footer>
    }
}
