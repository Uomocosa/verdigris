use bevy::prelude::Entity;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;

use crate::abilities;
use crate::legality;
use crate::rules;

pub fn compile_attack_trigger(
    source: Entity,
    ability: &abilities::TriggeredAbility,
    ability_ordinal: usize,
    binding: legality::TriggerBinding,
) -> Result<Option<Vec<Rule>>, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let legality::TriggerBinding {
        subject_var,
        is_definition_waived,
    } = binding;

    let abilities::TriggerEvent::Provided {
        subject,
        definition,
    } = &ability.event
    else {
        return Ok(None);
    };
    let definition_condition: &rules::Condition = definition;
    let candidate = Atom {
        rel: L::ATTACK_TRIGGER_CANDIDATE,
        terms: vec![
            Term::Var(L::ATTACKER_VAR),
            Term::Var(L::ATTACKED_PLAYER_VAR),
        ],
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
        rules::Condition::Defines(_) if is_definition_waived => None,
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
        "attack trigger candidate compiled"
    );
    holds.push(Rule {
        head: Atom {
            rel: L::ATTACK_TRIGGER_MATCH,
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
    use crate::legality;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::ROGUE_KAVU;
    use crate::testing::TestResult;
    use crate::turns;

    use super::compile_attack_trigger;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([ROGUE_KAVU]), P2]);
        let [kavu] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROGUE_KAVU)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([kavu]),
        ])?;
        game.read_rules(|answers, _legal| {
            let characteristics = answers.characteristics(*kavu, true);
            let compiled = compile_attack_trigger(
                *kavu,
                &characteristics.triggered_abilities[0],
                0,
                legality::TriggerBinding {
                    subject_var: legality::DatalogLegality::ATTACKER_VAR,
                    is_definition_waived: false,
                },
            )
            .unwrap();
            let compiled = compiled.unwrap();
            assert!(
                compiled
                    .iter()
                    .any(|rule| *rule.head.rel == *legality::DatalogLegality::ATTACK_TRIGGER_MATCH),
                "the attacks-alone ability compiles an attack trigger match rule"
            );
        })
        .unwrap();
        Ok(())
    }
}
