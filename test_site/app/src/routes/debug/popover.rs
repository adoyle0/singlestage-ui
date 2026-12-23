use leptos::prelude::*;
use singlestage::*;

#[component]
pub fn DebugPopover() -> impl IntoView {
    let open = RwSignal::new(false);

    view! {
        <Switch checked=open />

        <Popover open modal=true>
            <PopoverTrigger>
                <Button>"yo"</Button>
            </PopoverTrigger>
            <PopoverContent>"sup"</PopoverContent>
        </Popover>
    }
}
