use vocabulary::logic::event::Event;

use crate::abilities;
use crate::events;
use crate::legality;
use crate::rules;

pub fn cast_trigger_binding(
    answers: &rules::Rules,
    event: &events::Cast,
    ability: &abilities::TriggeredAbility,
) -> Result<Option<legality::TriggerBinding>, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let abilities::TriggerEvent::Provided { definition, .. } = &ability.event else {
        return Ok(None);
    };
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
    let definition_condition: &rules::Condition = definition;
    let subject_var = if candidate_entity == event.spell {
        L::SPELL_VAR
    } else if candidate_entity == *event.caster {
        L::CASTER_VAR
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

    use super::cast_trigger_binding;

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
            assert_eq!(
                cast_trigger_binding(answers, &event, &characteristics.triggered_abilities[0]),
                Ok(Some(legality::TriggerBinding {
                    subject_var: legality::DatalogLegality::SPELL_VAR,
                    is_definition_waived: false,
                }))
            );
        })
        .unwrap();
        Ok(())
    }
}
