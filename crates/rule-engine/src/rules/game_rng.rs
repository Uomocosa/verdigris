use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Deref, DerefMut, Resource};

#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Deref, DerefMut)]
pub struct GameRng(pub u64);

impl GameRng {
    #[must_use]
    pub const fn seeded(seed: u64) -> Self {
        Self(seed)
    }
}

#[atomic_delegates]
impl GameRng {
    pub fn next_u64(&mut self) -> u64 {}

    pub fn next_below(&mut self, n: usize) -> usize {}

    pub fn shuffle(&mut self, cards: &mut [bevy::prelude::Entity]) {}
}

#[cfg(test)]
mod tests {
    use super::GameRng;

    #[test]
    fn test_usage() {
        let mut first = GameRng::seeded(7);
        let mut second = GameRng::seeded(7);
        assert_eq!(first.next_u64(), second.next_u64());
        assert_eq!(first.next_below(10), second.next_below(10));
        let mut other = GameRng::seeded(8);
        assert_ne!(GameRng::seeded(7).next_u64(), other.next_u64());
    }
}
