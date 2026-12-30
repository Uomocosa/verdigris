use crate::BATTLEFIELD;
use crate::events;
use crate::rules;
use magic_vocabulary::logic::event::Event;

pub fn hooks<E: Event>(
    answers: &rules::Rules,
    event: &E,
) -> Vec<(rules::Then, Option<rules::EventId>)> {
    let mut out: Vec<(rules::Then, Option<rules::EventId>)> = answers
        .holder_changes(event, rules::Target::event::<E>())
        .into_iter()
        .filter_map(|change| match change {
            rules::Change::Hook {
                when, then, cause, ..
            } => {
                let bound = when.bind(event);
                answers
                    .eval(&bound, event, None)
                    .then_some((then, (!cause.is_empty()).then_some(cause)))
            }
            _ => None,
        })
        .collect();
    if answers.consulted_entities(event).is_empty() {
        for (permanent, _, zone) in answers.static_sources.iter() {
            if !answers.zones.contains(BATTLEFIELD, **zone) {
                continue;
            }
            for change in answers.changes(permanent, rules::Target::event::<E>()) {
                let rules::Change::Hook {
                    holder,
                    when,
                    then,
                    cause,
                } = change
                else {
                    continue;
                };
                if holder != rules::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY) {
                    continue;
                }
                let bound = when.bind(event);
                if !answers.eval(&bound, event, Some(permanent)) {
                    continue;
                }
                let rules::Then::Effects(effects) = then;
                let bound_effects = effects
                    .iter()
                    .map(|effect| rules::EffectPerformer.bind_then_source(effect, permanent, None))
                    .collect();
                out.push((
                    rules::Then::Effects(bound_effects),
                    (!cause.is_empty()).then_some(cause),
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::hooks;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([LABORATORY_MANIAC]), P2]);
        let [maniac] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LABORATORY_MANIAC)?;
        let player = p1.id;
        game.pass_priority()?;
        assert!(game.card(maniac).is_in(BATTLEFIELD).of(p1));
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    hooks(&answers, &events::DrawFromEmptyLibrary { player }),
                    Vec::new()
                );
                assert_eq!(hooks(&answers, &events::LoseGame { player }), Vec::new());
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_permanent_held_hook_binds_this_to_the_carrying_permanent() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([TAVERN_RUFFIAN]), P2]);
        let [tavern] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAVERN_RUFFIAN)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let at_night = events::BecomesNight {
                    cause: rules::EventId("502.2/day-night"),
                };
                let thens = hooks(&answers, &at_night);
                assert_eq!(thens.len(), 1, "702.145b: the daybound hook fires at night");
                let (rules::Then::Effects(effects), cause) = &thens[0];
                assert_eq!(
                    effects[0].object,
                    Some(rules::ArgRef::Entity(*tavern)),
                    "THIS is bound to the carrying permanent"
                );
                assert_eq!(
                    *cause,
                    Some(crate::keywords::daybound::DAYBOUND_CAUSE),
                    "702.145b: the hook’s transform is due to its daybound ability"
                );
                let at_day = events::BecomesDay {
                    cause: rules::EventId("502.2/day-night"),
                };
                assert!(
                    hooks(&answers, &at_day).is_empty(),
                    "702.145e: the front face up has no nightbound hook"
                );
            })
            .unwrap();
        Ok(())
    }
}
