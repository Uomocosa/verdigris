use bevy::prelude::Entity;

use crate::actions;
use crate::events;
use crate::players;
use vocabulary::logic;

pub const fn return_to_hand_choice(
    player: players::PlayerId,
    pick_source: Option<Entity>,
    source: Entity,
    filter: logic::Filter,
) -> actions::PickChoice {
    actions::PickChoice {
        id: actions::ChoiceId("602.2/return-to-hand"),
        player,
        source: pick_source,
        among: actions::Candidates::Matching {
            filter,
            context: events::AbilityContext {
                spell_or_ability: source,
            },
            check: actions::CandidateCheck::None,
        },
        count: actions::Count::exactly(1),
        ordered: false,
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::actions;
    use crate::effects;
    use crate::testing::*;

    use super::return_to_hand_choice;

    #[test]
    fn test_usage() {
        let (_game, [p1, _]) = MockGame::new([P1, P2]);
        let source = Entity::from_raw_u32(1).unwrap();
        let choice =
            return_to_hand_choice(p1.id, Some(source), source, effects::Filter::permanent());
        assert_eq!(choice.id, actions::ChoiceId("602.2/return-to-hand"));
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.source, Some(source));
        assert_eq!(choice.count, actions::Count::exactly(1));
        assert!(!choice.ordered);
    }
}
