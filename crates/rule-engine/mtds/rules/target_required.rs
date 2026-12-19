use bevy::prelude::Entity;

use crate::effects;
use crate::players;
use crate::rules;
use crate::stack;

pub fn target_required(
    answers: &rules::Rules,
    requirement: &effects::Target,
    spell: Entity,
    caster: players::PlayerId,
    paid_alternative: stack::PaidAlternative,
    paid_additional: stack::PaidAdditional<'_>,
) -> bool {
    requirement.when.as_ref().is_none_or(|when| {
        answers.requirement_holds(when, spell, caster, paid_alternative, paid_additional)
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::creature;
    use crate::effects;
    use crate::rules;
    use crate::stack::{PaidAdditional, PaidAlternative};
    use crate::testing::*;
    use vocabulary::THIS;
    use vocabulary::terms;

    use super::target_required;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let awake = terms::KeywordId("702.113a/awaken");
        let always = effects::target(1, creature());
        let on_awaken = effects::target(1, creature())
            .only_if(rules::Condition::PaidAlternativeCost(awake).of(THIS));
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(target_required(
                    &answers,
                    &always,
                    *bears,
                    p1.id,
                    PaidAlternative::InWorld,
                    PaidAdditional::InWorld,
                ));
                assert!(!target_required(
                    &answers,
                    &on_awaken,
                    *bears,
                    p1.id,
                    PaidAlternative::Settled(None),
                    PaidAdditional::Settled(&[]),
                ));
                assert!(target_required(
                    &answers,
                    &on_awaken,
                    *bears,
                    p1.id,
                    PaidAlternative::Settled(Some(awake)),
                    PaidAdditional::Settled(&[]),
                ));
            })
            .unwrap();
        Ok(())
    }
}
