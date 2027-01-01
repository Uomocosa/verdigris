use atomic_delegate_macros::atomic_delegates;

use magic_vocabulary::logic::Outcome;
use magic_vocabulary::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub id: terms::PlayerId,
    life_total: i32,
    pub(crate) counters: Vec<(terms::CounterId, u32)>,
}

impl Player {
    #[must_use]
    pub const fn new(
        id: terms::PlayerId,
        life_total: i32,
        counters: Vec<(terms::CounterId, u32)>,
    ) -> Self {
        Self {
            id,
            life_total,
            counters,
        }
    }
}

#[rustfmt::skip]
impl Player {
    #[must_use] pub const fn life(&self) -> i32 { self.life_total }


    #[must_use] pub fn lose_life(&self, amount: u32) -> Outcome { self.id.life().decrease(amount) }
}

#[atomic_delegates]
impl Player {
    #[must_use]
    pub fn lose_the_game(&self) -> Outcome {}

    #[must_use]
    pub fn counters(&self, kind: terms::CounterId) -> u32 {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::player::Player;
    use magic_vocabulary::terms;

    #[test]
    fn test_usage() {
        let player = Player::new(
            terms::PlayerId(Entity::from_bits(1)),
            20,
            vec![(magic_vocabulary::POISON, 10)],
        );
        assert_eq!(player.life(), 20);
        assert_eq!(player.counters(magic_vocabulary::POISON), 10);
        assert_eq!(player.counters(magic_vocabulary::CHARGE), 0);
        assert_eq!(player.lose_life(3).actions.len(), 1);
        assert_eq!(player.lose_the_game().actions.len(), 1);
    }
}
