use leptos::prelude::*;
use singlestage::*;

#[component]
pub fn DebugDialog() -> impl IntoView {
    let dialog_open = RwSignal::new(false);
    let alert_open = RwSignal::new(false);

    view! {
        <Dialog>
            <DialogTrigger>
                <Button>"Open"</Button>
            </DialogTrigger>
            <DialogContent>
                "hey" <DialogFooter>
                    <DialogAction>
                        <Button>"Action"</Button>
                    </DialogAction>
                    <DialogClose>
                        <Button>"Close"</Button>
                    </DialogClose>
                    <DialogCancel>
                        <Button>"Cancel"</Button>
                    </DialogCancel>
                    <Button>"Button"</Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>

        <Switch checked=dialog_open />
        <Dialog open=dialog_open modal=true>
            <DialogTrigger>
                <Button>"Open Modal"</Button>
            </DialogTrigger>
            <DialogContent>
                "hey" <DialogFooter>
                    <DialogAction>
                        <Button>"Action"</Button>
                    </DialogAction>
                    <DialogClose>
                        <Button>"Close"</Button>
                    </DialogClose>
                    <DialogCancel>
                        <Button>"Cancel"</Button>
                    </DialogCancel>
                    <Button>"Button"</Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>

        <AlertDialog>
            <AlertDialogTrigger>
                <Button>"Open Alert"</Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                "more intrusive hey" <AlertDialogFooter>
                    <AlertDialogAction>
                        <Button>"Action"</Button>
                    </AlertDialogAction>
                    <AlertDialogCancel>
                        <Button>"Cancel"</Button>
                    </AlertDialogCancel>
                    <Button>"Button"</Button>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>

        <Switch checked=alert_open />
        <AlertDialog open=alert_open modal=true>
            <AlertDialogTrigger>
                <Button>"Open Alert"</Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                "more intrusive hey" <AlertDialogFooter>
                    <AlertDialogAction>
                        <Button>"Action"</Button>
                    </AlertDialogAction>
                    <AlertDialogCancel>
                        <Button>"Cancel"</Button>
                    </AlertDialogCancel>
                    <Button>"Button"</Button>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>

        <Button>"button"</Button>
    }
}
