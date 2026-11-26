use leptos::prelude::*;
use singlestage::*;

#[component]
pub fn DialogExample() -> impl IntoView {
    view! {
        <Dialog class="sm:max-w-sm">
            <DialogTrigger>
                <Button variant="outline">"Open Dialog"</Button>
            </DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Edit profile"</DialogTitle>
                    <DialogDescription>
                        "Make changes to your profile here. Click save when you're
                        done."
                    </DialogDescription>
                </DialogHeader>
                <FieldGroup>
                    <FieldGroup>
                        <Field>
                            <Input value="Pedro Duarte">"Name"</Input>
                        </Field>
                        <Field>
                            <Input value="@peduarte">"Username"</Input>
                        </Field>
                    </FieldGroup>
                </FieldGroup>
                <DialogFooter>
                    <DialogCancel>
                        <Button>"Cancel"</Button>
                    </DialogCancel>
                    <DialogAction>
                        <Button>"Save changes"</Button>
                    </DialogAction>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
