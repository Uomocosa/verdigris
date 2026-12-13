use frogmyr::Value;
use vocabulary::datalog::constants::EVENT_ARG;
use vocabulary::logic::event::Event;

use crate::legality;
use crate::players;
use crate::rules;

pub fn legality_with_facts<E: Event>(
    answers: &rules::Rules,
    event: &E,
    viewer: players::PlayerId,
    facts: &frogmyr::Facts,
) -> Result<Option<rules::Legality>, legality::TranslationError> {
    if legality::Candidate::from_event(event).is_none() {
        return Ok(None);
    }
    let in_game = answers.players_in_game(rules::Players::All, Some(viewer));
    if !in_game.contains(&viewer) {
        return Ok(None);
    }
    let visible = legality::DatalogLegality::visible_entities(answers, viewer);
    let mut argued: Vec<Value> = Vec::new();
    let mut extended = facts.clone();
    for id in E::args() {
        let Some(argument) = event.arg(*id) else {
            continue;
        };
        let value = match argument {
            rules::ArgValue::Entity(found) => {
                if !visible.contains(&found) && answers.zones.get(found).is_err() {
                    return Ok(None);
                }
                Value::Entity(found.to_bits())
            }
            rules::ArgValue::Player(found) => {
                if !in_game.contains(&found) {
                    return Ok(None);
                }
                Value::Entity(found.to_bits())
            }
            rules::ArgValue::Amount(found) => Value::Int(i64::from(found)),
            rules::ArgValue::Event(found) => Value::Sym(*found),
            rules::ArgValue::Counter(found) => Value::Sym(*found),
            rules::ArgValue::Entities(_) => return Ok(None),
        };
        let _ = extended.add(EVENT_ARG, vec![Value::Sym(**id), value]);
        argued.push(value);
    }
    let (card_value, holder_value) = match argued.as_slice() {
        [first, second, ..] => (*first, *second),
        [only] => (*only, Value::Entity(viewer.to_bits())),
        [] => return Ok(None),
    };
    let mut program = legality::DatalogLegality::build_program(answers, event)?;
    let ability =
        legality::DatalogLegality::extend_activation_program(answers, &mut program, event);
    let derived = program.evaluate(&extended)?;
    let violated = |id: rules::RestrictionId| {
        let mut key = vec![Value::Sym(*E::ID), card_value, holder_value];
        key.extend(ability);
        key.push(Value::Sym(id.card));
        derived.contains(&legality::DatalogLegality::VIOLATES, &key)
    };
    let mut reasons: Vec<rules::Why> = Vec::new();
    let added =
        legality::DatalogLegality::holder_changes(answers, event, rules::Target::event::<E>())
            .into_iter()
            .filter_map(|change| match change {
                rules::Change::Restrict { restriction, .. } => Some(restriction),
                _ => None,
            });
    for restriction in legality::DatalogLegality::restrictions_for::<E>().into_iter().chain(added) {
        if violated(restriction.id) {
            reasons.push(rules::Why::Restriction(restriction.id));
        }
    }
    for (relation, tuple) in derived.iter() {
        if *relation != *legality::DatalogLegality::VIOLATES
            || tuple.first() != Some(&Value::Sym(*E::ID))
            || tuple.get(1) != Some(&card_value)
            || tuple.get(2) != Some(&holder_value)
            || (ability.is_some() && tuple.get(3) != ability.as_ref())
        {
            continue;
        }
        let Some(Value::Sym(id)) = tuple.last() else {
            continue;
        };
        if reasons
            .iter()
            .any(|reason| matches!(reason, rules::Why::Restriction(known) if known.card == *id))
        {
            continue;
        }
        reasons.push(rules::Why::Restriction(rules::RestrictionId::rule(id)));
    }
    bevy::log::trace!(
        target: "verdigris::legality",
        event_id = ?*E::ID,
        ?ability,
        card = ?card_value,
        holder = ?holder_value,
        ?reasons,
        "datalog legality verdict"
    );
    if !answers.performs(event) {
        reasons.push(rules::Why::NotPerformable);
    }
    if reasons.is_empty() {
        Ok(Some(rules::Legality::Legal))
    } else {
        Ok(Some(rules::Legality::Illegal(reasons)))
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::RESOLUTION_CAUSE;
    use crate::events;
    use crate::legality;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_NO_TOKENS;
    use crate::testing::TestResult;

    use super::legality_with_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let event = events::Play {
                card: *forest,
                player: players::PlayerId(*p1),
            };
            let facts = legality::DatalogLegality::project_facts(answers, players::PlayerId(*p1));
            let expected =
                legality::DatalogLegality::legality(answers, &event, players::PlayerId(*p1));
            assert_eq!(
                legality_with_facts(answers, &event, players::PlayerId(*p1), &facts),
                expected
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn oracle_matches_for_a_move_that_cannot_enter_the_battlefield() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS, TEST_NO_TOKENS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let battlefield = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let graveyard = game.zone_entity(p1, GRAVEYARD).unwrap();
        game.pass_priority()?;
        let viewer = players::PlayerId(*p1);
        game.read_rules(|answers, _legal| {
            let entering = events::MoveToZone {
                object: *bears,
                to: battlefield,
                from: Some(battlefield),
                cause: RESOLUTION_CAUSE,
                counters: Vec::new(),
                is_entering_tapped: false,
                then: None,
            };
            let burying = events::MoveToZone {
                to: graveyard,
                ..entering.clone()
            };
            let id = TEST_NO_TOKENS.restriction::<events::MoveToZone>().unwrap();
            assert_eq!(
                legality::DatalogLegality::legality(answers, &entering, viewer).unwrap(),
                Some(rules::Legality::Illegal(vec![rules::Why::Restriction(id)]))
            );
            assert_eq!(
                legality::DatalogLegality::legality(answers, &burying, viewer).unwrap(),
                Some(rules::Legality::Legal)
            );
            assert!(!answers.legal(&entering));
            assert!(answers.legal(&burying));
        })
        .unwrap();
        Ok(())
    }
}
