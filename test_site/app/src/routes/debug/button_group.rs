use leptos::prelude::*;
use singlestage::*;

#[component]
pub fn DebugButtonGroup() -> impl IntoView {
    view! {
        <ul>
            <li>"Corners should all be round"</li>
            <li>"Middles should all be flat"</li>
            <li>"No funny gaps or overlaps"</li>
            <li>"No weird highlighting"</li>
        </ul>

        <h1>"Normal"</h1>
        <ButtonGroup>
            <Button>"1"</Button>
            <Button>"2"</Button>
            <Button>"3"</Button>
        </ButtonGroup>

        <ButtonGroup orientation="vertical">
            <Button>"1"</Button>
            <Button>"2"</Button>
            <Button>"3"</Button>
        </ButtonGroup>

        <h1>"Tooltip"</h1>
        <ButtonGroup>
            <Tooltip>
                <TooltipTrigger>
                    <Button>"1"</Button>
                </TooltipTrigger>
                <TooltipContent>"1"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger>
                    <Button>"2"</Button>
                </TooltipTrigger>
                <TooltipContent>"2"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger>
                    <Button>"3"</Button>
                </TooltipTrigger>
                <TooltipContent>"3"</TooltipContent>
            </Tooltip>
        </ButtonGroup>

        <ButtonGroup orientation="vertical">
            <Tooltip>
                <TooltipTrigger>
                    <Button>"1"</Button>
                </TooltipTrigger>
                <TooltipContent>"1"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger>
                    <Button>"2"</Button>
                </TooltipTrigger>
                <TooltipContent>"2"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger>
                    <Button>"3"</Button>
                </TooltipTrigger>
                <TooltipContent>"3"</TooltipContent>
            </Tooltip>
        </ButtonGroup>

        <h1>"Dropdown/Popover"</h1>
        <ButtonGroup>
            <DropdownMenu>
                <DropdownMenuTrigger>
                    <Button>"1"</Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent>"1"</DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger>
                    <Button>"2"</Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent>"2"</DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger>
                    <Button>"3"</Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent>"3"</DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>

        <ButtonGroup orientation="vertical">
            <DropdownMenu>
                <DropdownMenuTrigger>
                    <Button>"1"</Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent>"1"</DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger>
                    <Button>"2"</Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent>"2"</DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger>
                    <Button>"3"</Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent>"3"</DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>

        <h1>"Input"</h1>
        <ButtonGroup>
            <Input class="w-8" />
            <Input class="w-8" />
            <Input class="w-8" />
        </ButtonGroup>

        <ButtonGroup orientation="vertical">
            <Input class="w-8" />
            <Input class="w-8" />
            <Input class="w-8" />
        </ButtonGroup>

        <h1>"Separator"</h1>
        <ButtonGroup>
            <Button variant="secondary" size="sm">
                "Copy"
            </Button>
            <ButtonGroupSeparator />
            <Button variant="secondary" size="sm">
                "Paste"
            </Button>
        </ButtonGroup>
        <ButtonGroup orientation="vertical">
            <Button variant="secondary" size="sm">
                "Copy"
            </Button>
            <ButtonGroupSeparator />
            <Button variant="secondary" size="sm">
                "Paste"
            </Button>
        </ButtonGroup>

        <h1>"Select"</h1>
        <ButtonGroup>
            <Select>
                <SelectOption>"1"</SelectOption>
            </Select>
            <Select>
                <SelectOption>"2"</SelectOption>
            </Select>
            <Select>
                <SelectOption>"3"</SelectOption>
            </Select>
        </ButtonGroup>

        <ButtonGroup orientation="vertical">
            <Select>
                <SelectOption>"1"</SelectOption>
            </Select>
            <Select>
                <SelectOption>"2"</SelectOption>
            </Select>
            <Select>
                <SelectOption>"3"</SelectOption>
            </Select>
        </ButtonGroup>
    }
}
