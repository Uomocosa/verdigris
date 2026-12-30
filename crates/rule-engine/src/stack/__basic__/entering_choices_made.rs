use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Component;
use derive_more::Deref;
use magic_vocabulary::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnteringChoicesMadeItem {
    pub id: terms::KeywordId,
    pub instance: u32,
    pub count: u32,
}

#[derive(Component, Debug, Clone, PartialEq, Eq, Default, Deref)]
pub struct EnteringChoicesMade {
    pub made: Vec<EnteringChoicesMadeItem>,
}

#[atomic_delegates]
impl EnteringChoicesMade {
    #[must_use]
    pub fn count(&self, id: terms::KeywordId, instance: u32) -> u32 {}

    pub fn record(&mut self, id: terms::KeywordId, instance: u32, count: u32) {}
}
