use magic_vocabulary::terms;

use crate::player::Player;

pub fn counters(player: &Player, kind: terms::CounterId) -> u32 {
    player
        .counters
        .iter()
        .find(|(held, _amount)| *held == kind)
        .map_or(0, |(_kind, amount)| *amount)
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::player::Player;
    use magic_vocabulary::terms;

    use super::counters;

    #[test]
    fn test_usage() {
        let player = Player::new(
            terms::PlayerId(Entity::from_bits(1)),
            20,
            vec![(magic_vocabulary::POISON, 10)],
        );
        assert_eq!(counters(&player, magic_vocabulary::POISON), 10);
        assert_eq!(counters(&player, magic_vocabulary::CHARGE), 0);
    }
}
