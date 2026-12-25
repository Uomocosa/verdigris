use crate::events;
use crate::rules;
use vocabulary::logic;
use vocabulary::logic::ArgValue;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn named_subject<E: Event>(
    _performer: &rules::EffectPerformer,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
) -> rules::NamedSubject {
    let Some(reference) = effect.object else {
        return rules::NamedSubject::Unnamed;
    };
    let answers = context.answers;
    let value = answers.resolve(reference, context.event).or_else(|| match reference {
        terms::ArgRef::Created | terms::ArgRef::Chosen => {
            (!context.created.is_empty()).then(|| ArgValue::Entities(context.created.clone()))
        }
        terms::ArgRef::LookedOne => {
            context.created.first().map(|picked| ArgValue::Entities(vec![*picked]))
        }
        terms::ArgRef::LookedRest => {
            context.created.get(1..).map(|rest| ArgValue::Entities(rest.to_vec()))
        }
        terms::ArgRef::ExiledLast => {
            context.created.last().map(|last| ArgValue::Entities(vec![*last]))
        }
        terms::ArgRef::ExiledNotCast => {
            (!context.created.is_empty()).then(|| ArgValue::Entities(context.created.clone()))
        }
        terms::ArgRef::SourceOf(id) if id == events::AbilityContext::SPELL_OR_ABILITY => {
            Some(ArgValue::Entity(context.source))
        }
        _ => None,
    });
    let entity = match value {
        Some(ArgValue::Entity(entity)) => Some(entity),
        Some(ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
        Some(ArgValue::Player(player)) => Some(*player),
        Some(ArgValue::Entities(entities)) => entities.first().copied(),
        _ => None,
    };
    rules::NamedSubject::Named(entity)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::logic;
    use vocabulary::terms;

    use super::named_subject;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app.update();
        let event = events::Draw {
            drawn: Vec::new(),
            player: p1.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        let bears = *bears;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let performer = rules::EffectPerformer;
                let plain = |object: Option<terms::ArgRef>| logic::Effect {
                    kind: terms::EffectKind::Exile,
                    follow_ups: [None, None, None, None],
                    then: None,
                    duration: terms::Duration::Instant,
                    target: None,
                    affected: None,
                    may: None,
                    object,
                };
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                assert_eq!(
                    named_subject(&performer, &plain(None), &context),
                    rules::NamedSubject::Unnamed
                );
                assert_eq!(
                    named_subject(
                        &performer,
                        &plain(Some(terms::ArgRef::Entity(bears))),
                        &context
                    ),
                    rules::NamedSubject::Named(Some(bears))
                );
                let bound = context.with_created(vec![bears]);
                assert_eq!(
                    named_subject(&performer, &plain(Some(terms::ArgRef::Created)), &bound),
                    rules::NamedSubject::Named(Some(bears))
                );
                assert_eq!(
                    named_subject(&performer, &plain(Some(terms::ArgRef::Chosen)), &context),
                    rules::NamedSubject::Named(None)
                );
            })
            .unwrap();
        Ok(())
    }
}
