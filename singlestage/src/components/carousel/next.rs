use super::CarouselContext;
use crate::Reactive;
use leptos::prelude::*;
use singlestage_macro::attrs;

#[attrs(global, button)]
/// A button that triggers the change to the next available carousel item.
#[component]
pub fn CarouselNext(
    /// The type of the button. Defaults to `submit`:
    /// Button types: submit | button | reset
    #[prop(optional, into)]
    button_type: MaybeProp<String>,

    #[prop(optional, into)] disabled: Reactive<bool>,
    /// Adds a CSS class to an element.
    #[prop(optional, into)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let carousel = expect_context::<CarouselContext>();

    let on_click = move |_| {
        let current_item = carousel.current_item.get_untracked();
        let num_items = carousel.num_items.get_untracked();

        // Wrap
        if current_item == num_items {
            carousel.current_item.set(1)
        } else {
            carousel.current_item.update(|cur| *cur += 1)
        }
    };

    view! {
        <button
            class=move || {
                format!("singlestage-carousel-next {}", class.get().unwrap_or_default())
            }
            disabled=disabled.get_untracked()
            on:click=on_click
            prop:disabled=move || disabled.get()
            type=button_type.get().unwrap_or("button".to_string())

            {..button_attrs}
            {..global_attrs_1}
            {..global_attrs_2}
        >
            <svg
                xmlns="http://www.w3.org/2000/svg"
                width="24"
                height="24"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                <path d="M5 12h14" />
                <path d="m12 5 7 7-7 7" />
            </svg>
        </button>
    }
}
