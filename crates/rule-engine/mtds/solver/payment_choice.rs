use bevy::prelude::Entity;

use crate::actions;
use crate::cards;
use crate::datalog;
use crate::players;
use crate::rules;
use crate::stack;

pub fn payment_choice(
    answers: &datalog::Answers,
    failures: &mut datalog::TranslationFailures,
    spell: Entity,
    controller: players::PlayerId,
    kind: &stack::PaymentChoice,
    unpaid: &cards::Cost,
) -> Option<actions::PickChoice> {
    let choice = datalog::Solver::payment_pick(spell, controller, kind, unpaid)?;
    let maximum = choice.count.max;
    let legal: Vec<Entity> = match datalog::Solver::pick_candidates(answers, &choice, controller) {
        Ok(listed) => listed
            .into_iter()
            .filter(|(_, legality)| *legality == rules::Legality::Legal)
            .map(|(entity, _)| entity)
            .collect(),
        Err(error) => {
            failures.push(error);
            Vec::new()
        }
    };
    if legal.is_empty() {
        return None;
    }
    let count = actions::Count::up_to(maximum.min(u32::try_from(legal.len()).unwrap_or(u32::MAX)));
    Some(actions::PickChoice {
        among: actions::Candidates::Fixed(legal.into_iter().collect()),
        count,
        ..choice
    })
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::cost;
    use crate::datalog;
    use crate::mana;
    use crate::stack;
    use crate::testing::*;
    use vocabulary::terms;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([WHITE_KNIGHT]).hand([LEDEV_GUARDIAN]).mana_pool(mana![3]),
            P2,
        ]);
        let [knight] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
        let [guardian] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
        game.play([p1.cast(guardian)])?;
        let [guardian] = game.stack().exactly::<1>(LEDEV_GUARDIAN)?;
        let mut failures = datalog::TranslationFailures::default();
        let picked = game.read_rules(|answers, _| {
            datalog::Solver::payment_choice(
                answers,
                &mut failures,
                *guardian,
                p1.id,
                &stack::PaymentChoice::MayPay {
                    colors: vec![terms::Color::White],
                    with: terms::CastCostPart::tap_exactly(1, vocabulary::card_text::creature()),
                },
                &cost![3, W],
            )
        });
        let Some(actions::PickChoice {
            among: actions::Candidates::Fixed(candidates),
            ..
        }) = picked.flatten()
        else {
            panic!("a white creature is a convoke candidate");
        };
        assert!(candidates.contains(&*knight));
        Ok(())
    }
}
