use vocabulary::logic::event::Event;

use crate::abilities;
use crate::events;
use crate::legality;
use crate::rules;

pub fn attack_trigger_binding(
    answers: &rules::Rules,
    event: &events::Attack,
    ability: &abilities::TriggeredAbility,
) -> Result<Option<legality::TriggerBinding>, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let abilities::TriggerEvent::Provided { definition, .. } = &ability.event else {
        return Ok(None);
    };
    let Some((_, holder)) =
        definition.events().into_iter().find(|(id, _)| *id == events::Attack::ID)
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
    let definition_condition: &rules::Condition = definition;
    let subject_var = if candidate_entity == event.attacker {
        L::ATTACKER_VAR
    } else if candidate_entity == *event.player {
        L::ATTACKED_PLAYER_VAR
    } else {
        return Err(legality::TranslationError::Untranslatable(
            definition_condition.clone(),
        ));
    };
    let is_definition_waived = definition.named().is_some_and(|named| {
        answers.waived(event, rules::Target::Definition(named.id), false, None)
    });
    Ok(Some(legality::TriggerBinding {
        subject_var,
        is_definition_waived,
    }))
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::legality;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::ROGUE_KAVU;
    use crate::testing::TestResult;
    use crate::turns;

    use super::attack_trigger_binding;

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
            let event = events::Attack {
                attacker: *kavu,
                player: p2.id,
            };
            assert_eq!(
                attack_trigger_binding(answers, &event, &characteristics.triggered_abilities[0]),
                Ok(Some(legality::TriggerBinding {
                    subject_var: legality::DatalogLegality::ATTACKER_VAR,
                    is_definition_waived: false,
                }))
            );
        })
        .unwrap();
        Ok(())
    }
}
