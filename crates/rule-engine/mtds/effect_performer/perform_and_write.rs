use bevy::prelude::Commands;

use crate::rules;
use vocabulary::logic;
use vocabulary::logic::event::Event;

pub fn perform_and_write<E: Event>(
    performer: &rules::EffectPerformer,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
    commands: &mut Commands,
    applied: &[rules::ReplacementInstance],
) {
    let mut effect = effect.clone();
    let mut context = context.clone();
    loop {
        let mut then = None;
        let mut created = Vec::new();
        let mut embedded_in_event = false;
        for output in performer.perform(&effect, &context) {
            embedded_in_event |= match &output {
                rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(event)) => {
                    event.then.is_some()
                }
                rules::EffectOutput::Event(rules::AnyEvent::LoseLife(event)) => {
                    event.then.is_some()
                }
                rules::EffectOutput::Event(rules::AnyEvent::Search(event)) => event.then.is_some(),
                rules::EffectOutput::Event(rules::AnyEvent::LookAtTop(event)) => {
                    event.then.is_some()
                }
                rules::EffectOutput::Event(rules::AnyEvent::ExileFromTop(event)) => {
                    event.then.is_some()
                }
                rules::EffectOutput::Event(rules::AnyEvent::RevealTop(event)) => {
                    event.then.is_some()
                }
                rules::EffectOutput::Event(rules::AnyEvent::RequestChoose(event)) => {
                    event.then.is_some()
                }
                _ => false,
            };
            let (objects, follow_up) = output.write(commands, applied);
            if follow_up.is_some() {
                then = follow_up;
                created = objects;
            } else if !objects.is_empty() {
                created = objects;
            }
        }
        let pending = (!embedded_in_event).then(|| effect.then.clone()).flatten();
        let Some(next) = then.or_else(|| pending.map(|next| *next)) else {
            bevy::log::trace!(
                target: "verdigris::perform_and_write",
                kind = ?effect.kind,
                "no follow-up output and no pending then: the chain is finished"
            );
            break;
        };
        effect = next;
        context = context.with_created(created);
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Commands;

    use crate::Attempt;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use crate::{effects, rules::EffectContext};
    use vocabulary::card_text;
    use vocabulary::logic;

    use super::perform_and_write;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let event = events::Draw {
            drawn: Vec::new(),
            player: p1.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        let definition: fn() -> logic::CardDefinition =
            vocabulary::testing::SOLDIER_TOKEN.definition;
        let effect =
            card_text::CreateEffect::of(1u32.into(), logic::TokenDefinition::from(definition))
                .then(|_| effects::draw(3).affected_by(events::Draw::PLAYER));
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands, answers: rules::Rules| {
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                perform_and_write(
                    &rules::EffectPerformer,
                    &effect,
                    &context,
                    &mut commands,
                    &[],
                );
                assert_eq!(context.event, &event);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut draws: bevy::prelude::MessageReader<Attempt<events::Draw>>| {
                    assert!(draws.read().any(|draw| draw.amount == 3));
                },
            )
            .unwrap();
    }
}
