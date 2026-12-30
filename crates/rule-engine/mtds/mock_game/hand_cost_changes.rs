use bevy::prelude::Entity;
use frogmyr::Program;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::terms;

use crate::datalog;
use crate::players;
use crate::testing;
use crate::zones;

pub fn hand_cost_changes(
    _game: &testing::MockGame,
    answers: &datalog::Answers,
    caster: players::PlayerId,
    cards: &[Entity],
) -> Result<Vec<(Entity, Entity, usize, u32)>, datalog::TranslationError> {
    let mut compiled = Vec::new();
    for entity in answers.rules.entities.iter() {
        let id = entity.id();
        if answers.rules.definitions.get(id).is_err() {
            continue;
        }
        compiled.extend(datalog::Solver::compile_card_cost_changes(
            &answers.rules,
            id,
        )?);
    }
    compiled.extend(datalog::Ruleset::considered_rules());
    let program = Program { rules: compiled }.canonical();
    let base_facts = datalog::Solver::project_facts_for_program(answers, caster, &program)?;
    let mut every_change: Vec<(Entity, Entity, usize, u32)> = Vec::new();
    for card in cards {
        let mut facts = base_facts.clone();
        datalog::Solver::form_facts(
            &answers.rules,
            &mut facts,
            *card,
            caster,
            terms::CastForm::Normal,
        );
        let _ = facts.add(
            datalog::Solver::ON_STACK,
            vec![Value::Entity(card.to_bits())],
        );
        let _ = facts.add(
            datalog::Solver::CAST_FROM,
            vec![
                Value::Entity(card.to_bits()),
                Value::Sym(datalog::Solver::zone_name(zones::ZoneName::Hand)),
            ],
        );
        let derived = program.evaluate(&facts)?;
        let mut found = Vec::new();
        for row in derived.matching(
            &datalog::Solver::COST_CHANGE,
            &[
                Term::Val(Value::Entity(card.to_bits())),
                Term::Var("Src"),
                Term::Var("Ord"),
                Term::Var("Times"),
            ],
        ) {
            let (Some(Value::Entity(source)), Some(Value::Int(ordinal)), Some(Value::Int(times))) =
                (row.get(1), row.get(2), row.get(3))
            else {
                continue;
            };
            let (Ok(ordinal), Ok(times)) = (usize::try_from(*ordinal), u32::try_from(*times))
            else {
                continue;
            };
            found.push((Entity::from_bits(*source), ordinal, times));
        }
        found.sort();
        found.dedup();
        bevy::log::trace!(
            target: "verdigris::601.2f",
            ?card,
            caster = ?caster,
            changes = ?found,
            "cost now evaluated as a hypothetical ordinary cast from hand"
        );
        every_change.extend(
            found.into_iter().map(|(source, ordinal, times)| (*card, source, ordinal, times)),
        );
    }
    every_change.sort();
    every_change.dedup();
    Ok(every_change)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::datalog;
    use crate::testing::*;

    use super::hand_cost_changes;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN]).hand([LIGHTNING_BOLT, GRIZZLY_BEARS]),
            P2,
        ]);
        let [thalia] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.pass_priority()])?;
        let found = {
            let mut states = bevy::ecs::system::SystemState::<(
                datalog::Answers,
                bevy::prelude::Res<actions::LegalActions>,
            )>::new(game.app.world_mut());
            let (answers, _legal) = states.get(game.app.world()).unwrap();
            hand_cost_changes(&game, &answers, p1.id, &[*bolt, *bears]).unwrap()
        };
        assert_eq!(found, vec![(*bolt, *thalia, 0, 1)]);
        assert!(
            found.iter().all(|(card, ..)| *card != *bears),
            "Thalia's increase is for noncreature spells, so the Bears see no change"
        );
        Ok(())
    }
}
