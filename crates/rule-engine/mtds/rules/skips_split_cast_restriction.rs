use bevy::prelude::Entity;

use crate::events;
use crate::rules;

pub fn skips_split_cast_restriction(
    answers: &rules::Rules,
    target: rules::Target,
    change: &rules::Change,
    holder: rules::ArgRef,
    entity: Entity,
) -> bool {
    target == rules::Target::event::<events::Cast>()
        && matches!(change, rules::Change::Restrict { .. })
        && holder == events::Cast::SPELL.into()
        && answers
            .definitions
            .get(entity)
            .is_ok_and(magic_vocabulary::logic::CardDefinition::is_split)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::HAND;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::skips_split_cast_restriction;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([ALIVE_WELL, GRIZZLY_BEARS]), P2]);
        let [split] = game.player(p1).cards_in(HAND).exactly::<1>(ALIVE_WELL)?;
        let [plain] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let change = rules::Change::Restrict {
            holder: events::Cast::SPELL.into(),
            restriction: magic_vocabulary::logic::RestrictionId::rule("601.2a/test")
                .restriction(magic_vocabulary::logic::Condition::True),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let cast = rules::Target::event::<events::Cast>();
                assert!(skips_split_cast_restriction(
                    &answers,
                    cast,
                    &change,
                    events::Cast::SPELL.into(),
                    *split
                ));
                assert!(!skips_split_cast_restriction(
                    &answers,
                    cast,
                    &change,
                    events::Cast::SPELL.into(),
                    *plain
                ));
                assert!(!skips_split_cast_restriction(
                    &answers,
                    rules::Target::event::<events::Play>(),
                    &change,
                    events::Cast::SPELL.into(),
                    *split
                ));
            })
            .unwrap();
        Ok(())
    }
}
