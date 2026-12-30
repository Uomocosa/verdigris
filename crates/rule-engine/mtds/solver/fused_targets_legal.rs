use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::CHOOSE_TARGETS;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;

pub fn fused_targets_legal(
    answers: &datalog::Answers,
    spell: Entity,
    controller: players::PlayerId,
    considered: &cards::CardDefinition,
    paid_alternative: stack::PaidAlternative,
    paid_additional: stack::PaidAdditional<'_>,
    failures: &mut datalog::TranslationFailures,
) -> bool {
    let modifications = rules::ModificationsCache::new(&answers.rules);
    let requirements: Vec<effects::Target> = considered
        .spell_ability()
        .map_or_else(Vec::new, terms::fused_target_requirements)
        .into_iter()
        .filter(|requirement| {
            answers.rules.target_required(
                requirement,
                spell,
                controller,
                paid_alternative,
                paid_additional,
            )
        })
        .collect();
    requirements.iter().all(|requirement| {
        if requirement.min == 0 {
            return true;
        }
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
            count: actions::Count::from_range(requirement.min, requirement.count),
            ordered: false,
        };
        let listed = datalog::Solver::pick_candidates(answers, &choice, controller);
        let has_legal = match &listed {
            Ok(listed) => listed.iter().any(|(candidate, legality)| {
                *legality == rules::Legality::Legal
                    && !datalog::Solver::restrictions_apply(
                        answers,
                        &modifications,
                        spell,
                        *candidate,
                    )
            }),
            Err(error) => {
                failures.push(error.clone());
                false
            }
        };
        bevy::log::trace!(
            target: "verdigris::601.2c",
            ?spell,
            ?controller,
            min = requirement.min,
            count = requirement.count,
            has_legal,
            listed = ?listed,
            "601.2c/702.102: whether this half of a fused spell has a legal target"
        );
        has_legal
    })
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::datalog;
    use crate::stack;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::fused_targets_legal;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.hand([WEAR_TEAR]), P2.battlefield([PERILOUS_MYR])]);
        let [wear] = game.player(p1).cards_in(HAND).exactly::<1>(WEAR_TEAR)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            let definition = answers.rules.definitions.get(*wear).unwrap();
            let considered = terms::CastForm::Fused.considered_definition(definition);
            let mut failures = datalog::TranslationFailures::default();
            assert!(
                !fused_targets_legal(
                    answers,
                    *wear,
                    p1.id,
                    &considered,
                    stack::PaidAlternative::Settled(None),
                    stack::PaidAdditional::Settled(&[]),
                    &mut failures,
                ),
                "601.2c: with no enchantment on the battlefield, Tear has no legal target"
            );
        })
        .unwrap();
        Ok(())
    }
}
