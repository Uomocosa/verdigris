use bevy::prelude::Entity;
use verdigris_rule_engine::cards;
use verdigris_rule_engine::stack;
use verdigris_rule_engine::testing;
use verdigris_rule_engine::zones;

use crate::{EngineHost, StackSnapshot, StackTarget};

pub fn stack_snapshot(
    host: &mut EngineHost,
    seats: [testing::TestPlayer; 2],
) -> Vec<StackSnapshot> {
    let first = seats.first().copied();
    let stack_zone =
        first.and_then(|seat| host.game.zone_entity(seat, verdigris_rule_engine::STACK));
    let mut stack_items =
        host.game.with_query::<(
            Entity,
            Option<&cards::CardDefinition>,
            Option<&cards::Controller>,
            Option<&stack::AbilityOnStack>,
            Option<&stack::ChosenTargets>,
            Option<&stack::ChosenTarget>,
            &zones::InZone,
        ), Vec<(Entity, Option<String>, Entity, Option<Entity>, Vec<Entity>)>>(
            |found| {
                found
                    .iter()
                    .filter(|(_, _, _, _, _, _, in_zone)| Some(***in_zone) == stack_zone)
                    .map(
                        |(entity, definition, controller, ability, targets, target, _)| {
                            let card_entity =
                                definition.map(|_| entity).or_else(|| ability.map(|a| a.source));
                            let collected: Vec<Entity> = match (targets, target) {
                                (Some(all), _) => all.targets.clone(),
                                (None, Some(one)) => vec![**one],
                                (None, None) => Vec::new(),
                            };
                            (
                                entity,
                                definition.map(|d| d.name.to_string()),
                                controller.map_or(Entity::PLACEHOLDER, |c| ***c),
                                card_entity,
                                collected,
                            )
                        },
                    )
                    .collect()
            },
        );
    stack_items.sort_by_key(|(entity, _, _, _, _)| entity.index());
    let mut stack: Vec<StackSnapshot> = Vec::new();
    for (entity, name, controller, card_entity, targets) in stack_items {
        let fallback_name = name.or_else(|| {
            card_entity
                .and_then(|source| host.game.get::<cards::CardDefinition>(source))
                .map(|d| d.name.to_string())
        });
        let mapped: Vec<StackTarget> = targets
            .iter()
            .map(|target| {
                if seats.iter().any(|seat| Entity::from(*seat) == *target) {
                    let seat = seats
                        .iter()
                        .position(|seat| Entity::from(*seat) == *target)
                        .map_or(u32::MAX, |seat| u32::try_from(seat).unwrap_or(u32::MAX));
                    StackTarget::Player(seat)
                } else {
                    StackTarget::Card(*target)
                }
            })
            .collect();
        stack.push(StackSnapshot {
            entity,
            name: fallback_name,
            controller_seat: seats
                .iter()
                .position(|seat| Entity::from(*seat) == controller)
                .map_or(u32::MAX, |seat| u32::try_from(seat).unwrap_or(u32::MAX)),
            card: card_entity,
            targets: mapped,
        });
    }
    stack
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::stack_snapshot;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let seats = host.players;
        assert_eq!(stack_snapshot(&mut host, seats), Vec::new());
    }
}
