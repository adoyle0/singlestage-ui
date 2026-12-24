use super::CarouselContext;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, li)]
/// Contains a single piece of content for the carousel.
#[component]
pub fn CarouselItem(children: Children) -> impl IntoView {
    let carousel = expect_context::<CarouselContext>();

    carousel.num_items.update(|num| *num += 1);

    view! {
        <li

            {..li_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            {children()}
        </li>
    }
}
