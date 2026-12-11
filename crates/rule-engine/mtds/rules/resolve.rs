use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use vocabulary::logic::event_args::EventArgs;

pub fn resolve<E: EventArgs>(
    answers: &rules::Rules,
    reference: rules::ArgRef,
    event: &E,
) -> Option<rules::ArgValue> {
    let defending_player = || {
        answers.entities.iter().find_map(|e| e.get::<players::DefendingPlayer>().map(|_| e.id()))
    };
    if let rules::ArgRef::TriggerArg(id) = reference {
        if let Some(value) = event.arg(id) {
            return Some(value);
        }
        let Some(rules::ArgValue::Entity(spell_or_ability)) =
            event.arg(events::AbilityContext::SPELL_OR_ABILITY)
        else {
            return None;
        };
        let ability = answers.entities.get(spell_or_ability).ok()?;
        return ability.get::<stack::AbilityOnStack>()?.event_args.arg(id);
    }
    if let rules::ArgRef::ControllerOfTriggerArg(id) = reference {
        bevy::log::trace!(target: "verdigris::resolve", ?id, reason = "J2b", "unresolved in J2a");
        return None;
    }
    if let rules::ArgRef::NewObjectIn { object, zone } = reference {
        return answers.resolve_new_object_in(object, zone, event);
    }
    if let rules::ArgRef::TopCardOfLibrary { player } = reference {
        return answers.resolve_top_card_of_library(player, event);
    }
    let id = match reference {
        rules::ArgRef::Arg(id) => return event.arg(id),
        rules::ArgRef::ControllerOf(id)
        | rules::ArgRef::OwnerOf(id)
        | rules::ArgRef::SourceOf(id)
        | rules::ArgRef::DefendingPlayerOf(id) => id,
        rules::ArgRef::TriggerArg(_)
        | rules::ArgRef::ControllerOfTriggerArg(_)
        | rules::ArgRef::NewObjectIn { .. }
        | rules::ArgRef::TopCardOfLibrary { .. }
        | rules::ArgRef::Created => return None,
    };
    let entity = match event.arg(id)? {
        rules::ArgValue::Entity(entity) => entity,
        rules::ArgValue::Player(player) => return Some(rules::ArgValue::Player(player)),
        rules::ArgValue::Entities(elements) => {
            let mut holders = elements.iter().filter_map(|element| {
                let found = answers.entities.get(*element).ok()?;
                if found.get::<players::Player>().is_some() {
                    Some(*element)
                } else {
                    match reference {
                        rules::ArgRef::ControllerOf(_) => found
                            .get::<cards::Controller>()
                            .map(|controller| ***controller)
                            .or_else(|| found.get::<cards::Owner>().map(|owner| ***owner)),
                        rules::ArgRef::OwnerOf(_) => found.get::<cards::Owner>().map(|o| ***o),
                        rules::ArgRef::DefendingPlayerOf(_) => defending_player(),
                        rules::ArgRef::Arg(_)
                        | rules::ArgRef::SourceOf(_)
                        | rules::ArgRef::NewObjectIn { .. }
                        | rules::ArgRef::TopCardOfLibrary { .. }
                        | rules::ArgRef::TriggerArg(_)
                        | rules::ArgRef::ControllerOfTriggerArg(_)
                        | rules::ArgRef::Created => None,
                    }
                }
            });
            let first = holders.next()?;
            return holders
                .all(|holder| holder == first)
                .then_some(rules::ArgValue::Player(players::PlayerId(first)));
        }
        rules::ArgValue::Amount(_) | rules::ArgValue::Event(_) | rules::ArgValue::Counter(_) => {
            return None;
        }
    };
    let found = answers.entities.get(entity).ok()?;
    if found.get::<players::Player>().is_some() {
        return Some(rules::ArgValue::Player(players::PlayerId(entity)));
    }
    if let rules::ArgRef::DefendingPlayerOf(_) = reference {
        return defending_player().map(|player| rules::ArgValue::Player(players::PlayerId(player)));
    }
    if let rules::ArgRef::SourceOf(_) = reference {
        let source = found.get::<stack::AbilityOnStack>().map_or(entity, |a| a.source);
        return Some(rules::ArgValue::Entity(source));
    }
    match reference {
        rules::ArgRef::ControllerOf(_) => found
            .get::<cards::Controller>()
            .map(|controller| rules::ArgValue::Player(**controller))
            .or_else(|| found.get::<cards::Owner>().map(|owner| rules::ArgValue::Player(**owner))),
        rules::ArgRef::OwnerOf(_) => {
            found.get::<cards::Owner>().map(|owner| rules::ArgValue::Player(**owner))
        }
        rules::ArgRef::Arg(_)
        | rules::ArgRef::SourceOf(_)
        | rules::ArgRef::DefendingPlayerOf(_)
        | rules::ArgRef::NewObjectIn { .. }
        | rules::ArgRef::TopCardOfLibrary { .. }
        | rules::ArgRef::TriggerArg(_)
        | rules::ArgRef::ControllerOfTriggerArg(_)
        | rules::ArgRef::Created => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::RESOLUTION_CAUSE;
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;
    use vocabulary::terms::arg_ref::{ATTACKED_PLAYER, DEFENDING_PLAYER};

    use super::resolve;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let damage = events::DealDamage {
            source: *bears,
            recipient: *p1.id,
            amount: 2,
            cause: RESOLUTION_CAUSE,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    resolve(&answers, events::DealDamage::SOURCE.controller(), &damage),
                    Some(rules::ArgValue::Player(p1.id))
                );
                assert_eq!(
                    resolve(
                        &answers,
                        rules::ArgRef::Arg(events::DealDamage::AMOUNT),
                        &damage
                    ),
                    Some(rules::ArgValue::Amount(2))
                );
            })
            .unwrap();

        let battlefield = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let moved = events::MoveToZone {
            object: *bears,
            to: battlefield,
            from: Some(battlefield),
            cause: RESOLUTION_CAUSE,
            counters: Vec::new(),
            is_entering_tapped: false,
            then: None,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    resolve(
                        &answers,
                        rules::ArgRef::Arg(events::MoveToZone::OBJECT),
                        &moved
                    ),
                    Some(rules::ArgValue::Entity(*bears))
                );
            })
            .unwrap();

        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = events::AbilityContext {
                    spell_or_ability: *bears,
                };
                assert_eq!(
                    resolve(&answers, DEFENDING_PLAYER, &context),
                    Some(rules::ArgValue::Player(p2.id))
                );
                let attack = events::Attack {
                    attacker: *bears,
                    player: p2.id,
                };
                let attacked = resolve(&answers, ATTACKED_PLAYER, &attack);
                assert_eq!(attacked, Some(rules::ArgValue::Player(p2.id)));
                assert_eq!(
                    attacked,
                    resolve(
                        &answers,
                        DEFENDING_PLAYER,
                        &events::AbilityContext {
                            spell_or_ability: *bears,
                        }
                    )
                );
            })
            .unwrap();
        Ok(())
    }
}
