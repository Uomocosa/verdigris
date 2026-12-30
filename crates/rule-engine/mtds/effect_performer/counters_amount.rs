use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::counters;
use crate::events;
use crate::rules;
use crate::zones;

pub fn counters_amount<E: Event>(
    _performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    kind: terms::CounterId,
    of: terms::ArgRef,
) -> u32 {
    let reference = of;
    let entity = context
        .answers
        .resolve(reference, context.event)
        .or_else(|| {
            (reference == terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY))
                .then_some(logic::ArgValue::Entity(context.source))
        })
        .and_then(|value| match value {
            logic::ArgValue::Entity(entity) => Some(entity),
            logic::ArgValue::ObjectOrPlayer(found) => Some(found.entity()),
            logic::ArgValue::Player(player) => Some(*player),
            logic::ArgValue::Entities(entities) => entities.first().copied(),
            logic::ArgValue::Amount(_)
            | logic::ArgValue::Event(_)
            | logic::ArgValue::Counter(_) => None,
        });
    let found = entity.and_then(|entity| context.answers.entities.get(entity).ok());
    let left_zone = found.is_some_and(|found| found.get::<zones::LeftZone>().is_some());
    let last_known = left_zone
        .then(|| found.and_then(|found| found.get::<zones::LastKnown>()))
        .flatten()
        .map(|last_known| last_known.counters.get(kind));
    let live = found.and_then(|found| found.get::<counters::Counters>()).map(|held| held.get(kind));
    let amount = if left_zone { last_known.or(live) } else { live };
    bevy::log::trace!(
        target: "verdigris::608.2h",
        ?reference,
        ?kind,
        left_zone,
        ?last_known,
        ?live,
        ?amount,
        "counter amount read"
    );
    amount.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::counters;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::THIS;

    use super::counters_amount;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([NESSIAN_ASP]).mana_pool(mana![12, G, G]), P2]);
        let [asp] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NESSIAN_ASP)?;
        game.play([p1.activate_ability(asp.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 4);
        assert_eq!(game.get::<counters::Counters>(asp), Some(expected));

        let asp = *asp;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let event = events::AbilityContext {
                    spell_or_ability: asp,
                };
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                assert_eq!(
                    counters_amount(
                        &rules::EffectPerformer,
                        &context,
                        PLUS_ONE_PLUS_ONE,
                        THIS.into()
                    ),
                    4
                );
            })
            .unwrap();
        Ok(())
    }
}
