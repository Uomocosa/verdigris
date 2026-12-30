use bevy::prelude::{Commands, Entity};

use crate::cards;
use crate::datalog;
use crate::stack;
use crate::zones;

pub fn move_to_stack(
    pending: &stack::PendingFreeCast,
    commands: &mut Commands,
    answers: &datalog::Answers,
    cast: &stack::FreeCast,
) -> Entity {
    let moved = zones::move_object(
        commands,
        cast.card,
        cast.definition.clone(),
        cast.owner,
        cast.has_token.then_some(cards::Token),
        cast.stack_zone,
    );
    commands.entity(moved).insert((
        cards::Controller(pending.player),
        stack::CastFromZone(cast.from_zone),
        stack::CastWithAlternativeCost(cast.alternative.clone()),
    ));
    if answers
        .rules
        .entities
        .get(cast.card)
        .is_ok_and(|entity| entity.get::<stack::CardCopy>().is_some())
    {
        commands.entity(moved).insert(stack::CardCopy);
    }
    if let Some(outcome) = &cast.outcome {
        commands.entity(moved).insert(outcome.clone());
    }
    bevy::log::debug!(
        target: "verdigris::118.9",
        card = ?cast.card,
        ?moved,
        caster = ?pending.player,
        from = ?cast.from,
        alternative_id = ?cast.alternative.id,
        "cast during resolution for an alternative cost"
    );
    moved
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, Query};

    use crate::HAND;
    use crate::STACK;
    use crate::cards;
    use crate::cost;
    use crate::datalog;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use crate::zones;
    use magic_vocabulary::terms;

    use super::move_to_stack;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let card = Entity::from(bears);
        game.app
            .world_mut()
            .run_system_once(
                move |mut commands: bevy::prelude::Commands,
                      answers: datalog::Answers,
                      lookup: zones::ZoneLookup,
                      query: Query<(&cards::CardDefinition, &cards::Owner)>| {
                    let stack_zone = lookup.find(STACK, None).unwrap();
                    let (definition, owner) = query.get(card).unwrap();
                    let alternative = terms::ActionCost::mana_only(
                        terms::KeywordId("702.35a/madness"),
                        cost![R],
                        terms::ZoneName::Hand,
                    );
                    let pending = stack::PendingFreeCast {
                        player: p1.id,
                        cause: rules::EventId("702.85/cascade"),
                        source: card,
                        cards: Vec::new(),
                        found: None,
                        amount: 0,
                        from: terms::ZoneName::Hand,
                        payment: terms::Payment::Instead(Box::new(alternative.clone())),
                    };
                    let cast = stack::FreeCast {
                        card,
                        definition: definition.clone(),
                        owner: *owner,
                        has_token: false,
                        stack_zone,
                        from_zone: stack_zone,
                        from: terms::ZoneName::Hand,
                        alternative,
                        outcome: None,
                    };
                    let moved = move_to_stack(&pending, &mut commands, &answers, &cast);
                    assert_ne!(moved, Entity::PLACEHOLDER);
                },
            )
            .unwrap();
        assert!(game.stack().has(GRIZZLY_BEARS));
        Ok(())
    }
}
