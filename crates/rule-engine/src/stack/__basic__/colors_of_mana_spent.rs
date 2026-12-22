use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Component;
use derive_more::Deref;

use crate::cards;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default, Deref)]
pub struct ColorsOfManaSpent(pub cards::ManaPool);

#[atomic_delegates]
impl ColorsOfManaSpent {
    #[must_use]
    pub fn count(self) -> u32 {}
}
