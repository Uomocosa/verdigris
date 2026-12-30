use std::collections::BTreeMap;

use bevy::prelude::Entity;

use crate::cards;
use crate::datalog;
use crate::effects;
use crate::players;
use crate::rules;
use crate::testing;

pub fn costs_now(
    game: &testing::MockGame,
    answers: &datalog::Answers,
    caster: players::PlayerId,
    cards: &[Entity],
) -> BTreeMap<Entity, Option<cards::Mana>> {
    let mut spells: Vec<Entity> = Vec::new();
    let mut bases: BTreeMap<Entity, cards::Mana> = BTreeMap::new();
    let mut every_card: BTreeMap<Entity, Option<cards::Mana>> = BTreeMap::new();
    for card in cards {
        let Some(definition) = answers.rules.definitions.get(*card).ok() else {
            every_card.insert(*card, None);
            continue;
        };
        if definition.type_line.types.contains(&cards::CardType::Land) {
            every_card.insert(*card, None);
            continue;
        }
        bases.insert(*card, definition.cost);
        spells.push(*card);
    }
    let changes_by_card = match game.hand_cost_changes(answers, caster, &spells) {
        Ok(changes) => {
            let mut grouped: BTreeMap<Entity, Vec<(Entity, usize, u32)>> = BTreeMap::new();
            for (card, source, ordinal, times) in changes {
                grouped.entry(card).or_default().push((source, ordinal, times));
            }
            Some(grouped)
        }
        Err(error) => {
            bevy::log::trace!(
                target: "verdigris::datalog::fallback",
                ?error,
                "cost changes are untranslatable; cost now is the printed cost"
            );
            None
        }
    };
    let mut changes_by_source: BTreeMap<Entity, Vec<Option<rules::Change>>> = BTreeMap::new();
    for card in &spells {
        let Some(base) = bases.get(card).copied() else {
            continue;
        };
        let mut increases: Vec<cards::Mana> = Vec::new();
        let mut reductions: Vec<cards::Mana> = Vec::new();
        let mut every_answer_read_back = true;
        if let Some(changes_by_card) = &changes_by_card {
            for (source, ordinal, times) in changes_by_card.get(card).into_iter().flatten() {
                let source_changes = changes_by_source.entry(*source).or_insert_with(|| {
                    datalog::Solver::ordered_cost_changes(
                        &answers.rules.characteristics(*source, false),
                    )
                    .iter()
                    .map(|entry| match entry {
                        effects::Modification::Continuous(continuous) => {
                            match &continuous.modification {
                                effects::Modification::Rule(rule) => Some(rule.change.clone()),
                                _ => None,
                            }
                        }
                        effects::Modification::Rule(rule) => Some(rule.change.clone()),
                        _ => None,
                    })
                    .collect()
                });
                let Some(Some(change)) = source_changes.get(*ordinal) else {
                    bevy::log::trace!(
                        target: "verdigris::datalog::fallback",
                        ?card,
                        ?source,
                        ordinal,
                        times,
                        "cost change answer cannot be read back from its source; cost now is the printed cost"
                    );
                    every_answer_read_back = false;
                    break;
                };
                match change {
                    rules::Change::CostIncrease { amount } => {
                        increases.push(amount.mana.times(*times));
                    }
                    rules::Change::CostReduction { amount } => {
                        reductions.push(amount.mana.times(*times));
                    }
                    _ => {}
                }
            }
        }
        let total = if every_answer_read_back {
            datalog::Solver::total_mana_cost(base, &increases, &reductions)
        } else {
            base
        };
        every_card.insert(*card, Some(total));
    }
    every_card
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::cost;
    use crate::datalog;
    use crate::mana;
    use crate::testing::*;

    use super::costs_now;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN])
                .hand([LIGHTNING_BOLT, FOREST])
                .mana_pool(mana![R]),
            P2,
        ]);
        let [_thalia] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.play([p1.pass_priority()])?;
        let found = {
            let mut states = bevy::ecs::system::SystemState::<(
                datalog::Answers,
                bevy::prelude::Res<actions::LegalActions>,
            )>::new(game.app.world_mut());
            let (answers, _legal) = states.get(game.app.world()).unwrap();
            costs_now(&game, &answers, p1.id, &[*bolt, *forest])
        };
        assert_eq!(found.get(&*bolt), Some(&Some(cost![1, R])));
        assert_eq!(found.get(&*forest), Some(&None), "a land has no cost now");
        Ok(())
    }
}
