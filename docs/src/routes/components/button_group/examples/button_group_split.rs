use leptos::prelude::*;
use singlestage::*;

#[component]
pub fn ButtonGroupSplitExample() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant="secondary">"Button"</Button>
            <ButtonGroupSeparator />
            <Button size="icon" variant="secondary">
                <span>{icon!(icondata::LuPlus)}</span>
            </Button>
        </ButtonGroup>
    }
}
