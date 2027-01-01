use bevy::prelude::Entity;
use verdigris_plugin::ReadError;

use crate::cards;
use crate::plugins;

pub fn read_all<F>(
    snapshot: &plugins::GameSnapshot,
    filter: &magic_vocabulary::logic::Filter,
    handle_for: &mut F,
) -> Result<Vec<magic_engine::ObjectSnapshot>, ReadError>
where
    F: FnMut(Entity) -> u32,
{
    let condition: magic_vocabulary::logic::Condition = filter.clone().into();
    {
        use magic_vocabulary::logic::{Comparison, Condition};
        let mut stack = vec![&condition];
        while let Some(current) = stack.pop() {
            let refused: Option<&'static str> = match current {
                Condition::All(children) | Condition::Any(children) => {
                    stack.extend(children.iter());
                    None
                }
                Condition::Not(inner)
                | Condition::Bracketed(inner)
                | Condition::CountOf(inner, _)
                | Condition::Of(_, inner)
                | Condition::Each(_, inner)
                | Condition::AnyPlayer(_, inner) => {
                    stack.push(inner);
                    None
                }
                Condition::Defines(named) => {
                    stack.push(&named.meaning);
                    None
                }
                Condition::Characteristic(_, comparison)
                | Condition::PlayerValue(_, comparison) => match comparison {
                    Comparison::Characteristic(_, _) | Comparison::PlayerQuantity(_, _) => {
                        Some("a comparison against another characteristic or quantity")
                    }
                    Comparison::OrMore(_)
                    | Comparison::OrLess(_)
                    | Comparison::Exactly(_)
                    | Comparison::GreaterThan(_)
                    | Comparison::LessThan(_) => None,
                },
                Condition::ArgAmount(_, _)
                | Condition::ArgCounter(_, _)
                | Condition::ArgAtLeastRemainingToughness(_)
                | Condition::Count(_, _)
                | Condition::ArgLitUpOn(_, _)
                | Condition::CausedBy(_)
                | Condition::EventIs(_, _)
                | Condition::ThisWay
                | Condition::Happened(_, _)
                | Condition::EachAssigned(_, _)
                | Condition::ControlledByTarget(_)
                | Condition::ActivationIsManaAbility(_)
                | Condition::ActivationTiming(_, _)
                | Condition::ActivationPermanentKind(_, _)
                | Condition::ActivationLimitIs(_, _)
                | Condition::ActivationWasUsed(_, _)
                | Condition::ControllerIs(_)
                | Condition::PaidAlternativeCost(_, _)
                | Condition::PaidAdditionalCost(_, _)
                | Condition::EnteringChoiceMade(_, _)
                | Condition::ChosenVariable(_, _)
                | Condition::CastFromZone(_)
                | Condition::CouldBeginToCast
                | Condition::LandPlayAvailable(_) => {
                    Some("a question about an event or ability that is not being asked")
                }
                _ => None,
            };
            if let Some(what) = refused {
                return Err(ReadError::UnsupportedFilter(format!(
                    "the engine cannot answer the filter {filter:?}: it asks {what}"
                )));
            }
        }
    }
    let event = magic_vocabulary::events::AbilityContext {
        spell_or_ability: Entity::PLACEHOLDER,
    };
    let mut objects = Vec::new();
    for (entity, controller, _owner, _face_down, world_since) in snapshot.permanents.iter() {
        if !snapshot.rules.eval(&condition, &event, Some(entity)) {
            continue;
        }
        let current = snapshot.rules.characteristics(entity, false);
        let names = if current.name.is_empty() {
            Vec::new()
        } else {
            vec![current.name.clone()]
        };
        objects.push(magic_engine::ObjectSnapshot {
            handle: handle_for(entity),
            names,
            controller: handle_for(current.controller.map_or(***controller, |live| *live)),
            toughness: current.power_toughness.map(|pt| pt.toughness),
            loyalty: current.loyalty,
            world_since: world_since.map(|since| **since),
            tapped: snapshot
                .rules
                .entities
                .get(entity)
                .is_ok_and(|found| found.contains::<cards::Tapped>()),
        });
    }
    Ok(objects)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use magic_vocabulary::card_text::tapped;
    use magic_vocabulary::prelude::creature;

    use crate::BATTLEFIELD;
    use crate::plugins::GameSnapshot;
    use crate::testing::*;

    use super::read_all;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().players([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [untapped] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [tapped_bear] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |snapshot: GameSnapshot| {
                let mut handles =
                    |entity: Entity| u32::try_from(entity.to_bits()).unwrap_or_default();
                let tapped_objects = read_all(&snapshot, &tapped(), &mut |entity: Entity| {
                    let _ = untapped;
                    handles(entity)
                })
                .expect("tapped is answered");
                assert_eq!(tapped_objects.len(), 1);
                assert_eq!(
                    tapped_objects.first().map(|object| object.handle),
                    Some(handles(*tapped_bear))
                );
                assert!(tapped_objects.first().is_some_and(|object| object.tapped));
                let untapped_objects =
                    read_all(&snapshot, &(!tapped()), &mut handles).expect("untapped is answered");
                assert_eq!(
                    untapped_objects.first().map(|object| object.handle),
                    Some(handles(*untapped))
                );
                let creatures =
                    read_all(&snapshot, &creature(), &mut handles).expect("creatures are answered");
                assert_eq!(creatures.len(), 2);
                assert!(creatures.iter().all(|creature| creature.toughness == Some(2)));
            })
            .unwrap();
        Ok(())
    }
}
