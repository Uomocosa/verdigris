use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::datalog;
use crate::effects;
use crate::players;
use crate::rules;
use crate::stack;

pub fn recheck_cast_verdict(
    answers: &datalog::Answers,
    card: Entity,
    viewer: players::PlayerId,
    form: terms::CastForm,
    verdict: rules::Legality,
    failures: &mut datalog::TranslationFailures,
) -> rules::Legality {
    if verdict != rules::Legality::Legal {
        return verdict;
    }
    let Ok(definition) = answers.rules.definitions.get(card) else {
        return verdict;
    };
    let considered = form.considered_definition(definition);
    if let Some(modes) = considered.spell_ability().and_then(|effect| effect.modes()) {
        let legal_modes =
            datalog::Solver::legal_modes(answers, card, viewer, form, modes, failures);
        let legal_count = u32::try_from(legal_modes.len()).unwrap_or(u32::MAX);
        if legal_count < answers.rules.mode_count(card, modes).min {
            bevy::log::trace!(
                target: "verdigris::700.2a",
                card = ?card,
                ?form,
                legal_modes = ?legal_modes,
                "700.2a: no mode can be chosen now, so the spell is not listed as castable"
            );
            return rules::Legality::Illegal(vec![rules::Why::NotPerformable]);
        }
        return verdict;
    }
    let base_alternative = match form {
        terms::CastForm::Alternative(id, instance) => Some((id, instance)),
        terms::CastForm::FaceDown(id)
        | terms::CastForm::Bestowed(id)
        | terms::CastForm::BackFace(id)
        | terms::CastForm::Prototype(id)
        | terms::CastForm::Mutating(id) => Some((id, 0)),
        terms::CastForm::Normal | terms::CastForm::SplitHalf(_) | terms::CastForm::Fused => None,
    };
    let requirements: Vec<effects::Target> =
        considered.spell_ability().map_or_else(Vec::new, terms::fused_target_requirements);
    for (alternative, additional) in
        datalog::Solver::paid_assignments(&requirements, base_alternative)
    {
        if datalog::Solver::fused_targets_legal(
            answers,
            card,
            viewer,
            &considered,
            stack::PaidAlternative::Settled(alternative),
            stack::PaidAdditional::Settled(&additional),
            failures,
        ) {
            return verdict;
        }
    }
    bevy::log::trace!(
        target: "verdigris::601.2c",
        card = ?card,
        ?form,
        "601.2c: a required target has no legal choice under any cost announcement, so the spell is not listed as castable"
    );
    rules::Legality::Illegal(vec![rules::Why::NotPerformable])
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::datalog;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::recheck_cast_verdict;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.hand([WEAR_TEAR, THINK_TWICE]),
            P2.battlefield([PERILOUS_MYR]),
        ]);
        let [wear] = game.player(p1).cards_in(HAND).exactly::<1>(WEAR_TEAR)?;
        let [twice] = game.player(p1).cards_in(HAND).exactly::<1>(THINK_TWICE)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            let mut failures = datalog::TranslationFailures::default();
            assert_eq!(
                recheck_cast_verdict(
                    answers,
                    *wear,
                    p1.id,
                    terms::CastForm::Fused,
                    rules::Legality::Legal,
                    &mut failures,
                ),
                rules::Legality::Illegal(vec![rules::Why::NotPerformable]),
                "601.2c/702.102: Tear has no legal target, so Fused is not castable"
            );
            assert_eq!(
                recheck_cast_verdict(
                    answers,
                    *twice,
                    p1.id,
                    terms::CastForm::Normal,
                    rules::Legality::Legal,
                    &mut failures,
                ),
                rules::Legality::Legal,
                "a spell with no target passes the recheck unchanged"
            );
        })
        .unwrap();
        let (mut game, [p1, ..]) = MockGame::new([
            P1.hand([MURDER, INTO_THE_FLOOD_MAW]),
            P2.battlefield([WHITE_KNIGHT, BONESPLITTER]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            let mut failures = datalog::TranslationFailures::default();
            assert_eq!(
                recheck_cast_verdict(
                    answers,
                    *murder,
                    p1.id,
                    terms::CastForm::Normal,
                    rules::Legality::Legal,
                    &mut failures,
                ),
                rules::Legality::Illegal(vec![rules::Why::NotPerformable]),
                "601.2c: Murder has no legal target while only White Knight is there"
            );
            assert_eq!(
                recheck_cast_verdict(
                    answers,
                    *maw,
                    p1.id,
                    terms::CastForm::Normal,
                    rules::Legality::Legal,
                    &mut failures,
                ),
                rules::Legality::Legal,
                "702.174m: Into the Flood Maw is castable by promising the gift, whose nonland target is legal"
            );
        })
        .unwrap();
        Ok(())
    }
}
