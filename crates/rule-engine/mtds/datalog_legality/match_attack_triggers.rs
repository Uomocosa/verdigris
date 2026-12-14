use bevy::prelude::Entity;
use frogmyr::Program;
use frogmyr::Term;
use frogmyr::Value;

use vocabulary::logic::event::Event;

use crate::cards;
use crate::events;
use crate::legality;
use crate::players;
use crate::rules;

pub fn match_attack_triggers(
    answers: &rules::Rules,
    event: &events::Attack,
) -> Result<Vec<legality::TriggerMatch>, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let found = answers.entities.get(event.attacker).ok();
    let viewer = found
        .and_then(|entity| entity.get::<cards::Controller>())
        .map_or(event.player, |controller| **controller);
    let is_trace_enabled =
        bevy::log::tracing::enabled!(target: "verdigris::603.2/datalog", bevy::log::Level::TRACE);
    let mut timed_from = is_trace_enabled.then(bevy::platform::time::Instant::now);
    let mut sources: Vec<Entity> = answers
        .entities
        .iter()
        .filter(|entity| {
            entity.get::<cards::OnBattlefield>().is_some()
                && answers.definitions.get(entity.id()).is_ok()
        })
        .map(|entity| entity.id())
        .collect();
    sources.sort();
    let mut program_rules = Vec::new();
    let mut controllers: Vec<(Entity, players::PlayerId)> = Vec::new();
    for source in sources {
        if let Some(found) = answers.entities.get(source).ok()
            && let Some(you) = found
                .get::<cards::Controller>()
                .map(|controller| **controller)
                .or_else(|| found.get::<cards::Owner>().map(|owner| **owner))
        {
            controllers.push((source, you));
        }
        let characteristics = answers.characteristics(source, true);
        for (ability_ordinal, ability) in characteristics.triggered_abilities.iter().enumerate() {
            let Some(binding) = L::attack_trigger_binding(answers, event, ability)? else {
                continue;
            };
            let key = legality::TriggerRulesKey {
                event: *events::Attack::ID,
                source,
                ability: ability.clone(),
                ability_ordinal,
                binding,
            };
            let cached = L::trigger_rules_cache(key, || {
                L::compile_attack_trigger(source, ability, ability_ordinal, binding)
            })?;
            if let Some(compiled) = cached.rules.as_ref() {
                program_rules.extend(compiled.iter().cloned());
            }
        }
    }
    let compile_us = timed_from.map_or(0, |started| started.elapsed().as_micros());
    let program = Program {
        rules: program_rules,
    }
    .canonical();
    let mut needed = program.base_relations();
    needed.remove(&L::ATTACK_TRIGGER_CANDIDATE);
    timed_from = is_trace_enabled.then(bevy::platform::time::Instant::now);
    let mut facts = L::project_facts_for(answers, viewer, &needed)?;
    let project_us = timed_from.map_or(0, |started| started.elapsed().as_micros());
    let _ = facts.add(
        L::ATTACK_TRIGGER_CANDIDATE,
        vec![
            Value::Entity(event.attacker.to_bits()),
            Value::Entity(event.player.to_bits()),
        ],
    );
    for (source, you) in controllers {
        let tuple = vec![
            Value::Entity(source.to_bits()),
            Value::Entity(you.to_bits()),
        ];
        let _ = facts.add(L::CONTROLLER, tuple);
    }
    timed_from = is_trace_enabled.then(bevy::platform::time::Instant::now);
    let derived = program.evaluate(&facts)?;
    let eval_us = timed_from.map_or(0, |started| started.elapsed().as_micros());
    timed_from = is_trace_enabled.then(bevy::platform::time::Instant::now);
    let mut found = Vec::new();
    for row in derived.matching(
        &L::ATTACK_TRIGGER_MATCH,
        &[Term::Var("Src"), Term::Var("Ord"), Term::Var("Holder")],
    ) {
        if let (Some(Value::Entity(source)), Some(Value::Int(ordinal)), Some(Value::Entity(holder))) =
            (row.first(), row.get(1), row.get(2))
            && let Ok(ordinal) = usize::try_from(*ordinal)
        {
            found.push(legality::TriggerMatch {
                source: Entity::from_bits(*source),
                ability_ordinal: ordinal,
                holder: Entity::from_bits(*holder),
            });
        }
    }
    found.sort();
    found.dedup();
    let extract_us = timed_from.map_or(0, |started| started.elapsed().as_micros());
    bevy::log::trace!(target: "verdigris::603.2/datalog",
        matches = found.len(), compile_us, project_us, eval_us, extract_us, "attack trigger matching");
    Ok(found)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::legality;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::ROGUE_KAVU;
    use crate::testing::TestResult;
    use crate::turns;

    use super::match_attack_triggers;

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
            let event = events::Attack {
                attacker: *kavu,
                player: p2.id,
            };
            assert_eq!(
                match_attack_triggers(answers, &event),
                Ok(vec![legality::TriggerMatch {
                    source: *kavu,
                    ability_ordinal: 0,
                    holder: *kavu,
                }])
            );
        })
        .unwrap();
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([ROGUE_KAVU, GRIZZLY_BEARS]), P2]);
        let [kavu] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROGUE_KAVU)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([kavu, bears]),
        ])?;
        game.read_rules(|answers, _legal| {
            for attacker in [*kavu, *bears] {
                let event = events::Attack {
                    attacker,
                    player: p2.id,
                };
                assert_eq!(match_attack_triggers(answers, &event), Ok(Vec::new()));
            }
        })
        .unwrap();
        Ok(())
    }
}
