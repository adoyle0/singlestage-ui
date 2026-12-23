use leptos::prelude::*;
use singlestage::*;

#[component]
pub fn InputGroupTooltipExample() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <InputGroup>
                <Input placeholder="Enter password" input_type="password" />
                <InputGroupAddon align="inline-end">
                    <Tooltip>
                        <TooltipTrigger>
                            <Button variant="ghost" aria_label="Info" size="icon-xs">
                                {icon!(icondata::LuInfo)}
                            </Button>
                        </TooltipTrigger>
                        <TooltipContent>
                            <p>"Password must be at least 8 characters"</p>
                        </TooltipContent>
                    </Tooltip>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <Input placeholder="Your email address" />
                <InputGroupAddon align="inline-end">
                    <Tooltip>
                        <TooltipTrigger>
                            <Button variant="ghost" aria_label="Help" size="icon-xs">
                                {icon!(icondata::FiHelpCircle)}
                            </Button>
                        </TooltipTrigger>
                        <TooltipContent>
                            <p>"We'll use this to send you notifications"</p>
                        </TooltipContent>
                    </Tooltip>
                </InputGroupAddon>
            </InputGroup>
            <InputGroup>
                <InputGroupAddon>
                    <Tooltip>
                        <TooltipTrigger>
                            <Button variant="ghost" aria_label="Help" size="icon-xs">
                                {icon!(icondata::FiHelpCircle)}
                            </Button>
                        </TooltipTrigger>
                        <TooltipContent side="left">
                            <p>"Click for help with API keys"</p>
                        </TooltipContent>
                    </Tooltip>
                </InputGroupAddon>
                <Input placeholder="Enter API key" />
            </InputGroup>
        </div>
    }
}

#[component]
pub fn DebugTooltip() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger>
                <Button variant="ghost" aria_label="Help" size="icon-xs">
                    {icon!(icondata::FiHelpCircle)}
                </Button>
            </TooltipTrigger>
            <TooltipContent side="right">
                <p>"Click for help with API keys"</p>
            </TooltipContent>
        </Tooltip>
        <InputGroupTooltipExample />

        <h1 class="text-4xl font-semibold">"Tooltip"</h1>

        <div class="my-4">
            <div class="flex">
                <For
                    each=move || ["start", "center", "end"]
                    key=|align| align.to_string()
                    let(align)
                >
                    <Tooltip>
                        <TooltipTrigger>
                            <Button class="w-[4rem]" variant="outline">
                                "-"
                            </Button>
                        </TooltipTrigger>
                        <TooltipContent align={align}>
                            <p>"Add to library"</p>
                        </TooltipContent>
                    </Tooltip>
                </For>
            </div>

            <div class="flex gap-16">
                <For each=move || ["left", "right"] key=|align| align.to_string() let(side)>
                    <div class="flex-col gap-2">
                        <For
                            each=move || ["start", "center", "end"]
                            key=|align| align.to_string()
                            let(align)
                        >
                            <Tooltip>
                                <TooltipTrigger>
                                    <Button class="w-[4rem]" variant="outline">
                                        "-"
                                    </Button>
                                </TooltipTrigger>
                                <TooltipContent align={align} side={side}>
                                    <p>"Add to library"</p>
                                </TooltipContent>
                            </Tooltip>
                        </For>
                    </div>
                </For>
            </div>

            <div class="flex">
                <For
                    each=move || ["start", "center", "end"]
                    key=|align| align.to_string()
                    let(align)
                >
                    <Tooltip>
                        <TooltipTrigger>
                            <Button class="w-[4rem]" variant="outline">
                                "-"
                            </Button>
                        </TooltipTrigger>
                        <TooltipContent align={align} side="bottom">
                            <p>"Add to library"</p>
                        </TooltipContent>
                    </Tooltip>
                </For>
            </div>
        </div>
    }
}
