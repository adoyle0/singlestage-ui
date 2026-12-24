use super::CarouselContext;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains the content portion of the carousel.
#[component]
pub fn CarouselContent(children: Children) -> impl IntoView {
    let carousel = expect_context::<CarouselContext>();

    let on_scroll_end = move |_ev| {
        if let Some(ul) = carousel.ul_ref.get_untracked() {
            // Apparently this can either output i32 or f64
            let scroll_left: f64 = ul.scroll_left().into();
            let width = ul.scroll_width();
            let scroll_step: f64 = (width / carousel.num_items.get_untracked()).into();

            let target: f64 = (scroll_left / scroll_step) + 1.0;

            carousel.current_item.update_untracked(|cur| {
                *cur = target
                    .round_ties_even()
                    .to_string()
                    .parse::<i32>()
                    .unwrap_or(i32::MAX)
            });
        }
    };

    view! {
        <ul
            on:scrollend=on_scroll_end
            node_ref=carousel.ul_ref

            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </ul>
    }
}
