use super::CarouselContext;
use leptos::{context::Provider, prelude::*};
use singlestage_macro::attrs;

#[attrs(global)]
/// Contains all the parts of a carousel.
#[component]
pub fn Carousel(
    children: Children,

    /// Apply classes to the element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let current_item = RwSignal::new(0);
    let num_items = RwSignal::new(0);
    let ul_ref = NodeRef::<leptos::html::Ul>::new();

    let context = CarouselContext {
        current_item,
        num_items,
        ul_ref,
    };

    // TODO: handle decreasing number of items?
    Effect::new(move || {
        let cur = current_item.get();
        let num_items = num_items.get_untracked();

        if cur == 0 {
            if num_items > 0 {
                current_item.set(1);
                return;
            } else {
                return;
            }
        }

        if let Some(ul_ref) = ul_ref.get() {
            let width = ul_ref.scroll_width();
            let scroll_step = width / num_items;

            // web-sys sometimes uses i32 and other times uses i64
            #[allow(clippy::useless_conversion)]
            ul_ref.set_scroll_left((scroll_step * (cur - 1)).into());
        }
    });

    view! {
        <div
            class=format!("singlestage-carousel {}", class.get().unwrap_or_default())

            {..global_attrs_1}
            {..global_attrs_2}
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}
