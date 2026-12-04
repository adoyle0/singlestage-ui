use leptos::prelude::*;
use singlestage::*;

#[component]
pub fn DebugSheet() -> impl IntoView {
    let open = RwSignal::new(false);

    view! {
        <h1>"Modal"</h1>
        <Switch checked=open />
        <br />
        <Sheet modal=true open>
            <SheetTrigger>
                <Button variant="outline" class="capitalize">
                    "Modal"
                </Button>
            </SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Edit profile"</SheetTitle>
                    <SheetDescription>
                        "Make changes to your profile here. Click save when you're
                        done."
                    </SheetDescription>
                </SheetHeader>
                <div class="no-scrollbar overflow-y-auto px-4">

                    <For each=move || 0..10 key=|i| i.to_string() let(_)>
                        <p class="mb-2 leading-relaxed">
                            "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed
                            do eiusmod tempor incididunt ut labore et dolore magna aliqua.
                            Ut enim ad minim veniam, quis nostrud exercitation ullamco
                            laboris nisi ut aliquip ex ea commodo consequat. Duis aute
                            irure dolor in reprehenderit in voluptate velit esse cillum
                            dolore eu fugiat nulla pariatur. Excepteur sint occaecat
                            cupidatat non proident, sunt in culpa qui officia deserunt
                            mollit anim id est laborum."
                        </p>
                    </For>
                </div>
                <SheetFooter>
                    <SheetClose>
                        <Button>"Save changes"</Button>
                    </SheetClose>
                    <SheetClose>
                        <Button variant="outline">"Cancel"</Button>
                    </SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>

        <h1>"Native"</h1>
        <Sheet>
            <SheetTrigger>
                <Button variant="outline" class="capitalize">
                    "Native"
                </Button>
            </SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Edit profile"</SheetTitle>
                    <SheetDescription>
                        "Make changes to your profile here. Click save when you're
                        done."
                    </SheetDescription>
                </SheetHeader>
                <div class="no-scrollbar overflow-y-auto px-4">

                    <For each=move || 0..10 key=|i| i.to_string() let(_)>
                        <p class="mb-2 leading-relaxed">
                            "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed
                            do eiusmod tempor incididunt ut labore et dolore magna aliqua.
                            Ut enim ad minim veniam, quis nostrud exercitation ullamco
                            laboris nisi ut aliquip ex ea commodo consequat. Duis aute
                            irure dolor in reprehenderit in voluptate velit esse cillum
                            dolore eu fugiat nulla pariatur. Excepteur sint occaecat
                            cupidatat non proident, sunt in culpa qui officia deserunt
                            mollit anim id est laborum."
                        </p>
                    </For>
                </div>
                <SheetFooter>
                    <SheetClose>
                        <Button>"Save changes"</Button>
                    </SheetClose>
                    <SheetClose>
                        <Button variant="outline">"Cancel"</Button>
                    </SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
