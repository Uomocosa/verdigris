use std::collections::BTreeSet;

use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::CHOOSE_TARGETS;
use crate::actions;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;

pub fn legal_modes(
    answers: &datalog::Answers,
    spell: Entity,
    controller: players::PlayerId,
    form: terms::CastForm,
    modes: &terms::Modes,
    failures: &mut datalog::TranslationFailures,
) -> BTreeSet<usize> {
    let paid_alternative = match form {
        terms::CastForm::Normal | terms::CastForm::SplitHalf(_) | terms::CastForm::Fused => None,
        terms::CastForm::Alternative(id, instance) => Some((id, instance)),
        terms::CastForm::FaceDown(id)
        | terms::CastForm::Bestowed(id)
        | terms::CastForm::BackFace(id)
        | terms::CastForm::Prototype(id)
        | terms::CastForm::Mutating(id) => Some((id, 0)),
    };
    let mut legal = BTreeSet::new();
    for (index, mode) in modes.modes.iter().enumerate() {
        let Some(requirement) = mode.target.as_ref().filter(|target| {
            answers.rules.target_required(
                target,
                spell,
                controller,
                stack::PaidAlternative::Settled(paid_alternative),
                stack::PaidAdditional::Settled(&[]),
            )
        }) else {
            legal.insert(index);
            continue;
        };
        let choice = actions::PickChoice {
            id: CHOOSE_TARGETS,
            player: controller,
            source: Some(spell),
            among: actions::Candidates::Matching {
                filter: effects::another(requirement.filter.clone()),
                context: events::AbilityContext {
                    spell_or_ability: spell,
                },
                check: actions::CandidateCheck::BecomeTarget,
            },
            count: actions::Count::exactly(requirement.count),
            ordered: false,
        };
        let listed = datalog::Solver::pick_candidates(answers, &choice, controller);
        let has_legal = match &listed {
            Ok(listed) => listed.iter().any(|(_, legality)| *legality == rules::Legality::Legal),
            Err(error) => {
                failures.push(error.clone());
                false
            }
        };
        bevy::log::trace!(
            target: "verdigris::700.2a",
            ?spell,
            ?controller,
            mode = index,
            has_legal,
            listed = ?listed,
            "700.2a: whether this mode can be chosen now"
        );
        if has_legal {
            legal.insert(index);
        }
    }
    legal
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::datalog;
    use crate::mana;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::legal_modes;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.hand([RED_ELEMENTAL_BLAST]).mana_pool(mana![R]),
            P2.battlefield([GLACIAL_STALKER, GRIZZLY_BEARS]),
        ]);
        let [blast] = game.player(p1).cards_in(HAND).exactly::<1>(RED_ELEMENTAL_BLAST)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            let definition = answers.rules.definitions.get(*blast).unwrap();
            let modes = definition.spell_ability().and_then(|effect| effect.modes()).unwrap();
            let mut failures = datalog::TranslationFailures::default();
            let legal = legal_modes(
                answers,
                *blast,
                p1.id,
                terms::CastForm::Normal,
                modes,
                &mut failures,
            );
            assert_eq!(legal, std::collections::BTreeSet::from([1]));
            assert!(
                failures.is_empty(),
                "700.2a: legal modes computed without translation errors"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn counter_mode_is_legal_while_a_blue_spell_is_on_the_stack() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.hand([DIVINATION, RED_ELEMENTAL_BLAST]).mana_pool(mana![2, U, R]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        let [blast] = game.player(p1).cards_in(HAND).exactly::<1>(RED_ELEMENTAL_BLAST)?;
        game.play([p1.cast(divination)])?;
        let [_divination_on_stack] = game.stack().exactly::<1>(DIVINATION)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            let definition = answers.rules.definitions.get(*blast).unwrap();
            let modes = definition.spell_ability().and_then(|effect| effect.modes()).unwrap();
            let mut failures = datalog::TranslationFailures::default();
            let legal = legal_modes(
                answers,
                *blast,
                p1.id,
                terms::CastForm::Normal,
                modes,
                &mut failures,
            );
            assert_eq!(legal, std::collections::BTreeSet::from([0]));
        })
        .unwrap();
        Ok(())
    }
}
