use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;
use magic_vocabulary::logic::event_args::EventArgs;

pub fn resolve_new_object_in<E: EventArgs>(
    answers: &rules::Rules,
    object: rules::ArgId,
    zone: rules::ArgId,
    event: &E,
) -> Option<rules::ArgValue> {
    let value = |id: rules::ArgId| -> Option<rules::ArgValue> {
        if let Some(found) = event.arg(id) {
            return Some(found);
        }
        let rules::ArgValue::Entity(spell_or_ability) =
            event.arg(events::AbilityContext::SPELL_OR_ABILITY)?
        else {
            return None;
        };
        let ability = answers.entities.get(spell_or_ability).ok()?;
        ability.get::<stack::AbilityOnStack>()?.event_args.arg(id)
    };
    let (Some(rules::ArgValue::Entity(old)), Some(rules::ArgValue::Entity(destination))) =
        (value(object), value(zone))
    else {
        return None;
    };
    let found = answers.entities.get(old).ok()?;
    let new = found.get::<zones::LeftZone>().map_or(old, |left| **left);
    let Ok(in_zone) = answers.in_zone.get(new) else {
        return None;
    };
    let Ok((_, name, _)) = answers.zones.get(destination) else {
        return None;
    };
    let is_public = matches!(
        *name,
        zones::ZoneName::Battlefield
            | zones::ZoneName::Graveyard
            | zones::ZoneName::Stack
            | zones::ZoneName::Exile
    );
    let resolved = is_public && answers.zones.contains(*name, **in_zone);
    bevy::log::trace!(
        target: "verdigris::400.7e",
        ?old,
        ?new,
        zone = ?*name,
        is_public,
        resolved,
        "new object in zone"
    );
    resolved.then_some(rules::ArgValue::Entity(new))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Commands, Entity};

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::cards;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use crate::zones;

    use super::resolve_new_object_in;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]), P2]);
        let [bears, hidden] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let old = Entity::from(bears);
        let hidden_old = Entity::from(hidden);
        let from = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let to = game.zone_entity(p1, GRAVEYARD).unwrap();
        let hand = game.zone_entity(p1, HAND).unwrap();
        let definition = game.get::<cards::CardDefinition>(old).unwrap();
        let owner = game.get::<cards::Owner>(old).unwrap();
        let hidden_definition = game.get::<cards::CardDefinition>(hidden_old).unwrap();
        let hidden_owner = game.get::<cards::Owner>(hidden_old).unwrap();

        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                zones::move_object(&mut commands, old, definition.clone(), owner, None, to);
                zones::move_object(
                    &mut commands,
                    hidden_old,
                    hidden_definition.clone(),
                    hidden_owner,
                    None,
                    hand,
                );
            })
            .unwrap();
        let [moved] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let new = Entity::from(moved);

        let to_graveyard = events::MoveToZone {
            exiled_by: None,
            object: old,
            from: Some(from),
            to,
            cause: rules::EventId("701.8a/destroy"),
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
        };
        let to_hand = events::MoveToZone {
            to: hand,
            ..to_graveyard.clone()
        };
        let into_hidden_zone = events::MoveToZone {
            object: hidden_old,
            to: hand,
            ..to_graveyard.clone()
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    resolve_new_object_in(
                        &answers,
                        events::MoveToZone::OBJECT,
                        events::MoveToZone::TO,
                        &to_graveyard,
                    ),
                    Some(rules::ArgValue::Entity(new))
                );
                assert_eq!(
                    resolve_new_object_in(
                        &answers,
                        events::MoveToZone::OBJECT,
                        events::MoveToZone::TO,
                        &to_hand,
                    ),
                    None,
                    "603.6c: checks for it only in the first zone that it went to"
                );
                assert_eq!(
                    resolve_new_object_in(
                        &answers,
                        events::MoveToZone::OBJECT,
                        events::MoveToZone::TO,
                        &into_hidden_zone,
                    ),
                    None,
                    "400.7e: hand is a hidden zone, so the new object cannot be found there"
                );
                let created_there = events::MoveToZone {
                    object: new,
                    ..to_graveyard.clone()
                };
                assert_eq!(
                    resolve_new_object_in(
                        &answers,
                        events::MoveToZone::OBJECT,
                        events::MoveToZone::TO,
                        &created_there,
                    ),
                    Some(rules::ArgValue::Entity(new)),
                    "111.1: a created object has no LeftZone but is found in the destination"
                );
            })
            .unwrap();
        Ok(())
    }
}
