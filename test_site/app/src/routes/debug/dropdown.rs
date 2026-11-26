use leptos::prelude::*;
use singlestage::*;

#[component]
pub fn DropdownComplexExample() -> impl IntoView {
    let view = RwSignal::new(vec!["sidebar".to_string()]);
    let theme = RwSignal::new("light".to_string());
    let notifications = RwSignal::new(vec!["email".to_string(), "push".to_string()]);

    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>
                <Button variant="outline">"Complex Menu"</Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-44">
                <DropdownMenuGroup>
                    <DropdownMenuLabel>"File"</DropdownMenuLabel>
                    <DropdownMenuItem>
                        {icon!(icondata::LuFile)} "New File"
                        <DropdownMenuShortcut>"⌘N"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        {icon!(icondata::LuFolder)} "New Folder"
                        <DropdownMenuShortcut>"⇧⌘N"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger>
                            {icon!(icondata::LuFolderOpen)} "Open Recent"
                        </DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuGroup>
                                <DropdownMenuLabel>"Recent Projects"</DropdownMenuLabel>
                                <DropdownMenuItem>
                                    {icon!(icondata::LuFileCode)} "Project Alpha"
                                </DropdownMenuItem>
                                <DropdownMenuItem>
                                    {icon!(icondata::LuFileCode)} "Project Beta"
                                </DropdownMenuItem>
                                <DropdownMenuSub>
                                    <DropdownMenuSubTrigger>
                                        {icon!(icondata::FiMoreHorizontal)} "More Projects"
                                    </DropdownMenuSubTrigger>
                                    <DropdownMenuSubContent>
                                        <DropdownMenuItem>
                                            {icon!(icondata::LuFileCode)} "Project Gamma"
                                        </DropdownMenuItem>
                                        <DropdownMenuItem>
                                            {icon!(icondata::LuFileCode)} "Project Delta"
                                        </DropdownMenuItem>
                                    </DropdownMenuSubContent>
                                </DropdownMenuSub>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuGroup>
                                <DropdownMenuItem>
                                    {icon!(icondata::LuFolderSearch)} "Browse..."
                                </DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        {icon!(icondata::LuSave)} "Save"
                        <DropdownMenuShortcut>"⌘S"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        {icon!(icondata::LuDownload)} "Export"
                        <DropdownMenuShortcut>"⇧⌘E"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuLabel>"View"</DropdownMenuLabel>
                    <DropdownMenuCheckboxGroup value=view>
                        <DropdownMenuCheckboxItem value="sidebar">
                            {icon!(icondata::LuEye)} "Show Sidebar"
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem value="status_bar">
                            {icon!(icondata::FiLayout)} "Show Status Bar"
                        </DropdownMenuCheckboxItem>
                    </DropdownMenuCheckboxGroup>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger>
                            {icon!(icondata::LuPalette)} "Theme"
                        </DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuGroup>
                                <DropdownMenuLabel>"Appearance"</DropdownMenuLabel>
                                <DropdownMenuRadioGroup value=theme>
                                    <DropdownMenuRadioItem value="light">
                                        {icon!(icondata::LuSun)} "Light"
                                    </DropdownMenuRadioItem>
                                    <DropdownMenuRadioItem value="dark">
                                        {icon!(icondata::LuMoon)} "Dark"
                                    </DropdownMenuRadioItem>
                                    <DropdownMenuRadioItem value="system">
                                        {icon!(icondata::LuMonitor)} "System"
                                    </DropdownMenuRadioItem>
                                </DropdownMenuRadioGroup>
                            </DropdownMenuGroup>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuLabel>"Account"</DropdownMenuLabel>
                    <DropdownMenuItem>
                        {icon!(icondata::LuUser)} "Profile"
                        <DropdownMenuShortcut>"⇧⌘P"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                    <DropdownMenuItem>{icon!(icondata::LuCreditCard)} "Billing"</DropdownMenuItem>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger>
                            {icon!(icondata::LuSettings)} "Settings"
                        </DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuGroup>
                                <DropdownMenuLabel>"Preferences"</DropdownMenuLabel>
                                <DropdownMenuItem>
                                    {icon!(icondata::LuKeyboard)} "Keyboard Shortcuts"
                                </DropdownMenuItem>
                                <DropdownMenuItem>
                                    {icon!(icondata::LuLanguages)} "Language"
                                </DropdownMenuItem>
                                <DropdownMenuSub>
                                    <DropdownMenuSubTrigger>
                                        {icon!(icondata::LuBell)} "Notifications"
                                    </DropdownMenuSubTrigger>
                                    <DropdownMenuSubContent>
                                        <DropdownMenuGroup>
                                            <DropdownMenuLabel>"Notification Types"</DropdownMenuLabel>
                                            <DropdownMenuCheckboxGroup value=notifications>
                                                <DropdownMenuCheckboxItem value="push">
                                                    {icon!(icondata::LuBell)} "Push Notifications"
                                                </DropdownMenuCheckboxItem>
                                                <DropdownMenuCheckboxItem value="email">
                                                    {icon!(icondata::LuMail)} "Email Notifications"
                                                </DropdownMenuCheckboxItem>
                                            </DropdownMenuCheckboxGroup>
                                        </DropdownMenuGroup>
                                    </DropdownMenuSubContent>
                                </DropdownMenuSub>
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuGroup>
                                <DropdownMenuItem>
                                    {icon!(icondata::LuShield)} "Privacy & Security"
                                </DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        {icon!(icondata::FiHelpCircle)} "Help & Support"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        {icon!(icondata::LuFileText)} "Documentation"
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem variant="destructive">
                        {icon!(icondata::LuLogOut)} "Sign Out"
                        <DropdownMenuShortcut>"⇧⌘Q"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
pub fn DebugDropdown() -> impl IntoView {
    let open = RwSignal::new(false);
    let dialog_open = RwSignal::new(false);

    view! {
        <h1 class="text-4xl font-semibold">"Dropdown Menu"</h1>
        <ul class="singlestage-ulist text-(--muted-foreground)">
            <li>"Console should log \"hey\" when clicked"</li>
            <li>"Console should log \"hey\" when tapped"</li>
            <li>
                "Console should log \"hey\" when selected with keyboard and "<Kbd>"Enter"</Kbd>
                " is pressed"
            </li>
        </ul>

        <h1>"Modal"</h1>
        <Switch checked=open />

        <DropdownMenu open modal=true>
            <DropdownMenuTrigger>
                <Button>"Modal"</Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuItem on:click=move |_| {
                    leptos::logging::log!("hey")
                }>"Click me"</DropdownMenuItem>
                <DropdownMenuItem dismiss=false>"No dismiss"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>

        <Dialog open=dialog_open>
            <DialogContent>"hey"</DialogContent>
        </Dialog>
        <DropdownMenu>
            <DropdownMenuTrigger>
                <Button>"Native"</Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuItem>"dismiss"</DropdownMenuItem>
                <DropdownMenuItem dismiss=false>"no dismiss"</DropdownMenuItem>
                <DropdownMenuItem as_child=true>
                    <Button>"as child"</Button>
                </DropdownMenuItem>
                <DropdownMenuItem as_child=true dismiss=false>
                    <Button>"as child no dismiss"</Button>
                </DropdownMenuItem>
                <DropdownMenuItem on:click=move |_ev| {
                    dialog_open.set(true);
                }>"open dialog"</DropdownMenuItem>
                <DropdownMenuItem
                    as_child=true
                    on:click=move |_ev| {
                        dialog_open.set(true);
                    }
                >
                    "as_child open dialog"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>

        <DropdownComplexExample />

        <p>"Positioning"</p>
        <For
            each=move || {
                [
                    ("top", "start"),
                    ("top", "center"),
                    ("top", "end"),
                    ("right", "start"),
                    ("right", "center"),
                    ("right", "end"),
                    ("bottom", "start"),
                    ("bottom", "center"),
                    ("bottom", "end"),
                    ("left", "start"),
                    ("left", "center"),
                    ("left", "end"),
                ]
            }
            key=|_| "42"
            let(variation)
        >
            <DropdownMenu>
                <DropdownMenuTrigger>
                    <Button size="xs">{variation.0}" "{variation.1}</Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent side={variation.0} align={variation.1}>
                    <DropdownMenuItem on:click=move |_| {
                        leptos::logging::log!("hey")
                    }>"Click me"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </For>
    }
}
