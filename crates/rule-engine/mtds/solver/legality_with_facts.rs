use frogmyr::Value;
use vocabulary::datalog::constants::EVENT_ARG;

use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::players;
use crate::rules;

pub fn legality_with_facts<E: DatalogEvent>(
    answers: &datalog::Answers,
    event: &E,
    viewer: players::PlayerId,
    facts: &frogmyr::Facts,
) -> Result<Option<rules::Legality>, datalog::TranslationError> {
    if datalog::Candidate::from_event(event).is_none() {
        return Ok(None);
    }
    let in_game = answers.rules.players_in_game(rules::Players::All, Some(viewer));
    if !in_game.contains(&viewer) {
        return Ok(None);
    }
    let visible = datalog::Solver::visible_entities(&answers.rules, viewer);
    let mut argued: Vec<Value> = Vec::new();
    let mut extended = facts.clone();
    for id in E::args() {
        let Some(argument) = event.arg(*id) else {
            continue;
        };
        #[rustfmt::skip]
        let value = match argument {
            found @ (rules::ArgValue::Entity(_) | rules::ArgValue::ObjectOrPlayer(_)) => {
                let Some(entity) = found.entity() else { return Ok(None) };
                if !visible.contains(&entity) && answers.rules.zones.get(entity).is_err() {
                    return Ok(None);
                }
                Value::Entity(entity.to_bits())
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
    let mut program = datalog::Solver::build_program(answers, event)?;
    let ability = datalog::Solver::extend_activation_program(&answers.rules, &mut program, event);
    let derived = program.evaluate(&extended)?;
    let violated = |id: rules::RestrictionId| {
        let mut key = vec![Value::Sym(*E::ID), card_value, holder_value];
        key.extend(ability);
        key.push(Value::Sym(id.card));
        derived.contains(&datalog::Solver::VIOLATES, &key)
    };
    let mut reasons: Vec<rules::Why> = Vec::new();
    let added = datalog::Solver::holder_changes(&answers.rules, event, rules::Target::event::<E>())
        .into_iter()
        .filter_map(|change| match change {
            rules::Change::Restrict { restriction, .. } => Some(restriction),
            _ => None,
        });
    for restriction in rules::Rules::base_restrictions::<E>().into_iter().chain(added) {
        if violated(restriction.id) {
            reasons.push(rules::Why::Restriction(restriction.id));
        }
    }
    for (relation, tuple) in derived.iter() {
        if *relation != *datalog::Solver::VIOLATES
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
    if !answers.rules.performs(event) {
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
    use crate::HAND;
    use crate::datalog;
    use crate::events;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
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
            let facts = datalog::Solver::project_facts(answers, players::PlayerId(*p1));
            let expected = datalog::Solver::legality(answers, &event, players::PlayerId(*p1));
            assert_eq!(
                legality_with_facts(answers, &event, players::PlayerId(*p1), &facts),
                expected
            );
        })
        .unwrap();
        Ok(())
    }
}
