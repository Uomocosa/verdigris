use bevy::prelude::Entity;

use crate::BATTLEFIELD;
use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;

pub fn group_objects<E: Event>(
    _performer: &rules::EffectPerformer,
    filter: &logic::Filter,
    context: &rules::EffectContext<'_, E>,
) -> Vec<Entity> {
    let names_zone = filter.names_zone();
    context
        .answers
        .entities
        .iter()
        .filter(|entity| {
            (names_zone
                || context
                    .answers
                    .in_zone
                    .get(entity.id())
                    .is_ok_and(|zone| context.answers.zones.contains(BATTLEFIELD, **zone)))
                && context.answers.eval(filter, context.event, Some(entity.id()))
        })
        .map(|entity| entity.id())
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::effects;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    use super::group_objects;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![R]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bolt).targeting(p2).pass_priority()])?;
        let [stacked] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let event = events::Draw {
                    drawn: Vec::new(),
                    player: p1.id,
                    amount: 1,
                    cause: rules::EventId("121.1/draw"),
                };
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                assert_eq!(
                    group_objects(&rules::EffectPerformer, &effects::creature(), &context),
                    vec![*bears],
                    "109.2: no zone named, the battlefield"
                );
                assert_eq!(
                    group_objects(&rules::EffectPerformer, &effects::spell(), &context),
                    vec![*stacked],
                    "109.2b: “spell” names the stack, the bolt is found there"
                );
            })
            .unwrap();
        Ok(())
    }
}
