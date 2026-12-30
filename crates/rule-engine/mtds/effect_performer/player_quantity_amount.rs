use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

use crate::events;
use crate::rules;

pub fn player_quantity_amount<E: Event>(
    _performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    found: terms::PlayerQuantityOf,
) -> u32 {
    let entity = match found.player {
        terms::Subject::One(terms::ArgRef::Created) => context.created.first().copied(),
        terms::Subject::One(terms::ArgRef::Chosen) => context.chosen_target,
        terms::Subject::One(reference) => context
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
            }),
        terms::Subject::Each(_) | terms::Subject::An(_) => None,
    };
    let value =
        entity.and_then(|entity| context.answers.player_value(found.quantity, entity, false));
    bevy::log::trace!(
        target: "verdigris::608.2h",
        quantity = ?found.quantity,
        subject = ?found.player,
        ?entity,
        ?value,
        "player quantity amount read"
    );
    u32::try_from(value.unwrap_or_default()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::YOU;
    use magic_vocabulary::card_text;

    use super::player_quantity_amount;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.life(13).hand([GRIZZLY_BEARS]).battlefield([GRIZZLY_BEARS]),
            P2,
        ]);
        let [battlefield_bears] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let source = *battlefield_bears;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let event = events::AbilityContext {
                    spell_or_ability: source,
                };
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                assert_eq!(
                    player_quantity_amount(
                        &rules::EffectPerformer,
                        &context,
                        card_text::life().of(YOU)
                    ),
                    13
                );
                assert_eq!(
                    player_quantity_amount(
                        &rules::EffectPerformer,
                        &context,
                        card_text::cards_in_hand().of(YOU)
                    ),
                    1
                );
            })
            .unwrap();
        Ok(())
    }
}
