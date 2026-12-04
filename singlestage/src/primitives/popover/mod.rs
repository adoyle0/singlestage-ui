mod item;
pub use item::*;

mod content;
mod group;
mod shortcut;
mod sub;

pub use content::*;
pub use group::*;
pub use shortcut::*;
pub use sub::*;

use crate::Reactive;

#[derive(Clone, Default)]
pub(crate) struct PopoverContext {
    pub is_mobile: Reactive<bool>,
    pub modal: Reactive<bool>,
    pub open: Reactive<bool>,
    pub side: Reactive<String>,
    pub target_id: Reactive<String>,
    pub trigger_id: Reactive<String>,
}

#[derive(Clone, Default)]
pub(crate) struct MenuGroupContext {
    pub heading_id: Reactive<String>,
}

#[derive(Clone, Default)]
pub(crate) struct MenuSubContext {
    pub modal: Reactive<bool>,
    pub open: Reactive<bool>,
    pub target_id: Reactive<String>,
    pub trigger_id: Reactive<String>,
}
