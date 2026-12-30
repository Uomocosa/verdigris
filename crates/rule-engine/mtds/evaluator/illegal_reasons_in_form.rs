use crate::events;
use crate::rules;
use crate::rust;

pub fn illegal_reasons_in_form(
    rules: &rules::Rules,
    event: &events::Cast,
    form: magic_vocabulary::terms::CastForm,
) -> Vec<rules::Why> {
    let mut reasons = rust::Evaluator::illegal_reasons(rules, event, None);
    if rules.announced_form_usable(event.spell, event.caster, form) {
        reasons.retain(|reason| {
            !matches!(reason, rules::Why::Restriction(id) if *id == events::cast::NOT_IN_HAND)
        });
    }
    if !rules.announced_form_usable(event.spell, event.caster, form)
        && !reasons
            .iter()
            .any(|reason| matches!(reason, rules::Why::Restriction(id) if *id == events::cast::NOT_IN_HAND))
    {
        reasons.push(rules::Why::Restriction(events::cast::NOT_IN_HAND));
    }
    reasons
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::GRAVEYARD;
    use crate::events;
    use crate::rules;
    use crate::rust;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;
    use magic_vocabulary::terms;

    use super::illegal_reasons_in_form;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.graveyard([THINK_TWICE]), P2]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let event = events::Cast {
                    spell: *think_twice,
                    caster: p1.id,
                };
                assert_eq!(
                    illegal_reasons_in_form(&answers, &event, terms::CastForm::Normal),
                    vec![rules::Why::Restriction(events::cast::NOT_IN_HAND)]
                );
                assert_eq!(
                    illegal_reasons_in_form(
                        &answers,
                        &event,
                        terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
                    ),
                    Vec::new()
                );
                assert!(rust::Evaluator::legal_in_form(
                    &answers,
                    &event,
                    terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
                ));
            })
            .unwrap();
        Ok(())
    }
}
