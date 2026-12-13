use bevy::prelude::Entity;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::abilities;
use crate::events;
use crate::legality;
use crate::rules;

pub fn compile_cast_trigger(
    answers: &rules::Rules,
    event: &events::Cast,
    source: Entity,
    ability: &abilities::TriggeredAbility,
    ability_ordinal: usize,
) -> Result<Option<Vec<Rule>>, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let abilities::TriggerEvent::Provided {
        subject,
        definition,
    } = &ability.event
    else {
        return Ok(None);
    };
    let definition_condition: &rules::Condition = definition;
    let Some((_, holder)) = definition.events().into_iter().find(|(id, _)| *id == events::Cast::ID)
    else {
        return Ok(None);
    };
    let candidate_entity = match answers.resolve(holder, event) {
        Some(rules::ArgValue::Entity(found)) => Some(found),
        Some(rules::ArgValue::Player(player)) => Some(*player),
        _ => None,
    };
    let Some(candidate_entity) = candidate_entity else {
        return Ok(None);
    };
    let subject_var = if candidate_entity == event.spell {
        L::SPELL_VAR
    } else if candidate_entity == *event.caster {
        L::CASTER_VAR
    } else {
        return Err(legality::TranslationError::Untranslatable(
            definition_condition.clone(),
        ));
    };
    let candidate = Atom {
        rel: L::CAST_TRIGGER_CANDIDATE,
        terms: vec![Term::Var(L::SPELL_VAR), Term::Var(L::CASTER_VAR)],
    };
    let source_term = Term::Val(Value::Entity(source.to_bits()));
    let subject_condition: &rules::Condition = subject;
    let mut holds = Vec::new();
    let mut next_hold = 0;
    let mut translate = |condition: &rules::Condition, viewpoint_is_none: bool| {
        L::translate_trigger_condition(
            condition,
            subject_var,
            &source_term,
            &candidate,
            &mut holds,
            &mut next_hold,
            viewpoint_is_none,
        )
    };
    let subject_head = translate(subject_condition, false)?;
    let definition_head = match definition_condition {
        rules::Condition::Defines(named)
            if answers.waived(event, rules::Target::Definition(named.id), false, None) =>
        {
            None
        }
        rules::Condition::Defines(named) => {
            let default = (named.default)();
            let default_condition: &rules::Condition = &default;
            Some(translate(default_condition, false)?)
        }
        other => Some(translate(other, false)?),
    };
    let intervening_head = match &ability.intervening_if {
        None => None,
        Some(condition) => Some(translate(condition, true)?),
    };
    let mut body = vec![Literal::Pos(candidate), Literal::Pos(subject_head)];
    if let Some(head) = definition_head {
        body.push(Literal::Pos(head));
    }
    if let Some(head) = intervening_head {
        body.push(Literal::Pos(head));
    }
    bevy::log::trace!(
        target: "verdigris::603.2/datalog",
        source = ?source,
        ability_ordinal,
        "cast trigger candidate compiled"
    );
    holds.push(Rule {
        head: Atom {
            rel: L::CAST_TRIGGER_MATCH,
            terms: vec![
                source_term,
                Term::Val(Value::Int(
                    i64::try_from(ability_ordinal).unwrap_or(i64::MAX),
                )),
                Term::Var(subject_var),
            ],
        },
        body,
    });
    Ok(Some(holds))
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::events;
    use crate::legality;
    use crate::mana;
    use crate::players;
    use crate::testing::Card;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use vocabulary::testing::MONASTERY_SWIFTSPEAR;

    use super::compile_cast_trigger;

    #[test]
    fn test_usage() -> TestResult {
        const MONASTERY_SWIFTSPEAR_CARD: Card = Card::from_reference(MONASTERY_SWIFTSPEAR);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MONASTERY_SWIFTSPEAR_CARD]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [swiftspear] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MONASTERY_SWIFTSPEAR_CARD)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [their_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bolt).targeting(their_bears)])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.read_rules(|answers, _legal| {
            let characteristics = answers.characteristics(*swiftspear, true);
            let event = events::Cast {
                spell: *bolt_on_stack,
                caster: players::PlayerId(*p1),
            };
            let compiled = compile_cast_trigger(
                answers,
                &event,
                *swiftspear,
                &characteristics.triggered_abilities[0],
                0,
            )
            .unwrap();
            let compiled = compiled.unwrap();
            assert!(
                compiled
                    .iter()
                    .any(|rule| *rule.head.rel == *legality::DatalogLegality::CAST_TRIGGER_MATCH),
                "the prowess ability compiles a cast trigger match rule"
            );
        })
        .unwrap();
        Ok(())
    }
}
