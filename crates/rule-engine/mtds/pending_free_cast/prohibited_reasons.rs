use crate::datalog;
use crate::events;
use crate::rules;
use crate::stack;

pub fn prohibited_reasons(
    pending: &stack::PendingFreeCast,
    failures: &mut datalog::TranslationFailures,
    answers: &datalog::Answers,
    cast: &stack::FreeCast,
) -> Vec<rules::Why> {
    let permission = datalog::Solver::legality_or_illegal_in_form(
        answers,
        &events::Cast {
            spell: cast.card,
            caster: pending.player,
        },
        pending.player,
        failures,
        vocabulary::terms::CastForm::Alternative(cast.alternative.id, cast.alternative.instance),
    );
    let waived_by_the_effect: [rules::RestrictionId; 4] = [
        events::cast::NO_PRIORITY,
        events::cast::SORCERY_TIMING,
        events::cast::NOT_IN_HAND,
        events::cast::NOT_OWNED,
    ];
    let prohibited: Vec<rules::Why> = match &permission {
        Some(rules::Legality::Legal) | None => Vec::new(),
        Some(rules::Legality::Illegal(reasons)) => reasons
            .iter()
            .filter(|reason| match reason {
                rules::Why::Restriction(id) => !waived_by_the_effect.contains(id),
                _ => true,
            })
            .copied()
            .collect(),
    };
    bevy::log::debug!(
        target: "verdigris::608.2g",
        card = ?cast.card,
        caster = ?pending.player,
        ?permission,
        prohibited = ?prohibited,
        "601.3/608.2g: a cast during resolution follows 601.2a-i except priority, so the timing, priority, zone and ownership restrictions of an ordinary cast do not apply, but a rule prohibiting the cast (702.50b epic) still does; permission None (no solver row, e.g. a card revealed from a library, which the solver does not project as a cast candidate) means this cast is not checked against \"can't cast\" effects such as epic at all, even though a player can begin to cast a spell only if no rule or effect prohibits that player from casting it (601.3)"
    );
    prohibited
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, Query, ResMut};

    use crate::HAND;
    use crate::STACK;
    use crate::cards;
    use crate::cost;
    use crate::datalog;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use crate::zones;
    use vocabulary::terms;

    use super::prohibited_reasons;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let card = Entity::from(bears);
        game.app
            .world_mut()
            .run_system_once(
                move |mut failures: ResMut<datalog::TranslationFailures>,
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
                        cost: Some(alternative.clone()),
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
                    assert!(
                        prohibited_reasons(&pending, &mut failures, &answers, &cast).is_empty(),
                        "601.3: no rule prohibits this cast, so a cast during resolution may proceed"
                    );
                },
            )
            .unwrap();
        Ok(())
    }
}
