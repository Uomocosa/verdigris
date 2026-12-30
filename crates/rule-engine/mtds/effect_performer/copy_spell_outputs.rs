use crate::events;
use crate::players;
use crate::rules;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn copy_spell_outputs<E: Event>(
    performer: &rules::EffectPerformer,
    count: &terms::Amount,
    player: players::PlayerId,
    except: Option<terms::KeywordId>,
    context: &rules::EffectContext<'_, E>,
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    let mut outputs = Vec::new();
    let amount = performer.resolve_amount(count, context);
    bevy::log::debug!(
        target: "verdigris::707.10",
        spell = ?context.source,
        player = ?player,
        amount,
        count = ?count,
        "copying a spell"
    );
    if amount > 0 {
        outputs.push(rules::EffectOutput::Event(rules::AnyEvent::CopySpell(
            events::CopySpell {
                spell: context.source,
                player,
                amount,
                cause,
                except,
            },
        )));
    }
    outputs
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::HAND;
    use crate::PLAYER;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use magic_vocabulary::{THIS, card_text, terms};

    use super::copy_spell_outputs;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let event = events::AbilityContext {
                    spell_or_ability: Entity::PLACEHOLDER,
                };
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = copy_spell_outputs(
                    &rules::EffectPerformer,
                    &terms::Amount::Fixed(1),
                    context.controller,
                    None,
                    &context,
                    rules::EventId("608.2/resolve"),
                );
                assert_eq!(outputs.len(), 1);
                let storm: terms::Amount = card_text::happened(PLAYER.cast(card_text::spell()))
                    .within(terms::THIS_TURN)
                    .before(THIS)
                    .count()
                    .into();
                let stormed = copy_spell_outputs(
                    &rules::EffectPerformer,
                    &storm,
                    context.controller,
                    None,
                    &context,
                    rules::EventId("608.2/resolve"),
                );
                assert!(stormed.is_empty());
            })
            .unwrap();
        Ok(())
    }
}
