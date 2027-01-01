use crate::SidebarContext;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// A clickable rail on the inner edge of the sidebar that works as an open button.
#[component]
pub fn SidebarRail(
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let sidebar = expect_context::<SidebarContext>();

    view! {
        <button
            class=move || format!("singlestage-sidebar-rail {}", class.get().unwrap_or_default())
            on:click=move |_| sidebar.open.set(!sidebar.open.get_untracked())
        />
    }
}
