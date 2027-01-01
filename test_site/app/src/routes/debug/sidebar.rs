use leptos::prelude::*;
use singlestage::*;

#[component]
pub fn DebugSidebar() -> impl IntoView {
    view! {
        <p>"Everything should look the same"</p>

        <h1>"Closed"</h1>
        <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16" modal=true open=false>
            <Sidebar>
                <SidebarContent>"hey"</SidebarContent>
                <SidebarRail />
            </Sidebar>
            <div class="inset-ring inset-ring-(--destructive) w-full h-full">"modal closed"</div>
        </SidebarProvider>

        <h1>"Left"</h1>
        <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16">
            <Sidebar>
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
            <div class="inset-ring inset-ring-(--destructive) w-full h-full">"no inset"</div>
        </SidebarProvider>

        <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16">
            <Sidebar>
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
            <SidebarInset>
                <div class="inset-ring inset-ring-(--destructive) w-full h-full">"inset"</div>
            </SidebarInset>
        </SidebarProvider>

        <h1>"Right"</h1>
        <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16" side="right">
            <div class="inset-ring inset-ring-(--destructive) w-full h-full">"no inset"</div>
            <Sidebar>
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
        </SidebarProvider>

        <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16" side="right">
            <SidebarInset>
                <div class="inset-ring inset-ring-(--destructive) w-full h-full">"inset"</div>
            </SidebarInset>
            <Sidebar>
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
        </SidebarProvider>

        <h1>"Icon left Full left"</h1>
        <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16" modal=true open=false>
            <Sidebar collapsible="icon">
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
            <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16">
                <Sidebar>
                    <SidebarContent>"hey"</SidebarContent>
                </Sidebar>
            </SidebarProvider>
            <div class="inset-ring inset-ring-(--destructive) w-full h-full">"no inset"</div>
        </SidebarProvider>

        <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16" modal=true open=false>
            <Sidebar collapsible="icon">
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
            <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16">
                <Sidebar>
                    <SidebarContent>"hey"</SidebarContent>
                </Sidebar>
            </SidebarProvider>
            <SidebarInset>
                <div class="inset-ring inset-ring-(--destructive) w-full h-full">"inset"</div>
            </SidebarInset>
        </SidebarProvider>

        <h1>"Icon left Full right"</h1>
        <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16" modal=true open=false>
            <Sidebar collapsible="icon">
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
            <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16" side="right">
                <div class="inset-ring inset-ring-(--destructive) w-full h-full">"no inset"</div>
                <Sidebar>
                    <SidebarContent>"hey"</SidebarContent>
                </Sidebar>
            </SidebarProvider>
        </SidebarProvider>

        <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16" modal=true open=false>
            <Sidebar collapsible="icon">
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
            <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16" side="right">
                <SidebarInset>
                    <div class="inset-ring inset-ring-(--destructive) w-full h-full">"inset"</div>
                </SidebarInset>
                <Sidebar>
                    <SidebarContent>"hey"</SidebarContent>
                </Sidebar>
            </SidebarProvider>
        </SidebarProvider>

        <h1>"Icon right Full left"</h1>
        <SidebarProvider
            class="inset-ring inset-ring-(--destructive) h-16"
            modal=true
            open=false
            side="right"
        >
            <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16">
                <Sidebar>
                    <SidebarContent>"hey"</SidebarContent>
                </Sidebar>
                <div class="inset-ring inset-ring-(--destructive) w-full h-full">"no inset"</div>
            </SidebarProvider>
            <Sidebar collapsible="icon">
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
        </SidebarProvider>

        <SidebarProvider
            class="inset-ring inset-ring-(--destructive) h-16"
            modal=true
            open=false
            side="right"
        >
            <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16">
                <Sidebar>
                    <SidebarContent>"hey"</SidebarContent>
                </Sidebar>
                <SidebarInset>
                    <div class="inset-ring inset-ring-(--destructive) w-full h-full">"inset"</div>
                </SidebarInset>
            </SidebarProvider>
            <Sidebar collapsible="icon">
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
        </SidebarProvider>

        <h1>"Icon right Full right"</h1>
        <SidebarProvider
            class="inset-ring inset-ring-(--destructive) h-16"
            modal=true
            open=false
            side="right"
        >
            <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16" side="right">
                <div class="inset-ring inset-ring-(--destructive) w-full h-full">"no inset"</div>
                <Sidebar>
                    <SidebarContent>"hey"</SidebarContent>
                </Sidebar>
            </SidebarProvider>
            <Sidebar collapsible="icon">
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
        </SidebarProvider>

        <SidebarProvider
            class="inset-ring inset-ring-(--destructive) h-16"
            modal=true
            open=false
            side="right"
        >
            <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16" side="right">
                <SidebarInset>
                    <div class="inset-ring inset-ring-(--destructive) w-full h-full">"inset"</div>
                </SidebarInset>
                <Sidebar>
                    <SidebarContent>"hey"</SidebarContent>
                </Sidebar>
            </SidebarProvider>
            <Sidebar collapsible="icon">
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
        </SidebarProvider>

        <h1>"Overflow"</h1>
        <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16">
            <Sidebar>
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
            <div class="inset-ring inset-ring-(--destructive) min-h-[100px]">"no inset"</div>
        </SidebarProvider>

        <SidebarProvider class="inset-ring inset-ring-(--destructive) h-16">
            <Sidebar>
                <SidebarContent>"hey"</SidebarContent>
            </Sidebar>
            <SidebarInset>
                <div class="inset-ring inset-ring-(--destructive) min-h-[100px]">"inset"</div>
            </SidebarInset>
        </SidebarProvider>
    }
}
