use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::Entity;

use crate::players;
use crate::rules;
use crate::testing;

pub fn legal_by_card(
    game: &mut testing::MockGame,
    holder: players::PlayerId,
    card: Entity,
    legality: fn(&rules::Rules, Entity, players::PlayerId) -> rules::Legality,
) -> bool {
    game.app
        .world_mut()
        .run_system_once(move |rules: rules::Rules| {
            legality(&rules, card, holder) == rules::Legality::Legal
        })
        .is_ok_and(|outcome| outcome)
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::mana;
    use crate::testing::*;

    use super::legal_by_card;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.companion(KAHEERA_THE_ORPHANGUARD).empty_library().mana_pool(mana![3]),
            P2,
        ]);
        let companion = game.revealed_companion().expect("the revealed companion was spawned");
        game.app.update();
        assert!(legal_by_card(
            &mut game,
            p1.id,
            companion,
            datalog::Solver::companion_legality
        ));
    }
}
