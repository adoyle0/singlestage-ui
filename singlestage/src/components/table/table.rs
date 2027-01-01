use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains all the part of a table component.
#[component]
pub fn Table(
    children: Children,

    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <div class="singlestage-table-container">
            <table
                class=move || { format!("singlestage-table {}", class.get().unwrap_or_default()) }

                {..global_attrs_1}
                {..global_attrs_2}
            >
                {children()}
            </table>
        </div>
    }
}
