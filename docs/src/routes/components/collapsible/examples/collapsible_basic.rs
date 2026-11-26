use leptos::prelude::*;
use singlestage::*;

#[component]
pub fn CollapsibleBasicExample() -> impl IntoView {
    view! {
        <Card class="w-full max-w-sm">
            <CardContent>
                <div class="rounded-md [&:has(>*[aria-expanded='true'])]:bg-(--muted)">
                    <Collapsible>
                        <CollapsibleTrigger>
                            <Button
                                variant="ghost"
                                class="w-full flex justify-between aria-expanded:[&_svg]:rotate-180"
                            >
                                <span>"Product details"</span>
                                <span class="ml-full">{icon!(icondata::LuChevronDown)}</span>
                            </Button>
                        </CollapsibleTrigger>
                        <CollapsibleContent class="flex flex-col items-start gap-2 p-2.5 pt-0 text-sm">
                            <p>
                                "This panel can be expanded or collapsed to reveal additional
                                content."
                            </p>
                            <Button size="xs">"Learn More"</Button>
                        </CollapsibleContent>
                    </Collapsible>
                </div>
            </CardContent>
        </Card>
    }
}
