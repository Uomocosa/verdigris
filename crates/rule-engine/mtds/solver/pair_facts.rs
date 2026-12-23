use bevy::prelude::Entity;

use crate::abilities;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;
use frogmyr::Facts;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::datalog;

#[rustfmt::skip]
pub fn pair_facts(
    answers: &rules::Rules,
    modifications: &rules::ModificationsCache<'_, '_, '_>,
    facts: &mut Facts,
    card: Entity,
    player: players::PlayerId,
    play_holders: &std::collections::HashSet<Entity>,
    cast_holders: &std::collections::HashSet<Entity>,
    attack_holders: &std::collections::HashSet<Entity>,
    activate_holders: &std::collections::HashSet<Entity>,
) -> (u64, u64) {
    let mut pairs_run = 0_u64;
    let mut pairs_skipped = 0_u64;
    let play = events::Play { card, player };
    let consulted = answers.consulted_entities(&play);
    if consulted.iter().any(|(_, entity)| play_holders.contains(entity)) {
        pairs_run = pairs_run.saturating_add(1);
        datalog::Solver::pair_facts_for(answers, modifications, facts, &play, card, *player, *events::Play::ID, &rules::ArgRef::Arg(events::Play::CARD), &rules::ArgRef::Arg(events::Play::PLAYER));
    } else {
        pairs_skipped = pairs_skipped.saturating_add(1);
    }
    let cast = events::Cast { spell: card, caster: player };
    let consulted = answers.consulted_entities(&cast);
    if consulted.iter().any(|(_, entity)| cast_holders.contains(entity)) {
        pairs_run = pairs_run.saturating_add(1);
        datalog::Solver::pair_facts_for(answers, modifications, facts, &cast, card, *player, *events::Cast::ID, &rules::ArgRef::Arg(events::Cast::SPELL), &rules::ArgRef::Arg(events::Cast::CASTER));
    } else {
        pairs_skipped = pairs_skipped.saturating_add(1);
    }
    let attack = events::Attack { attacker: card, player };
    let consulted = answers.consulted_entities(&attack);
    if consulted.iter().any(|(_, entity)| attack_holders.contains(entity)) {
        pairs_run = pairs_run.saturating_add(1);
        datalog::Solver::pair_facts_for(answers, modifications, facts, &attack, card, *player, *events::Attack::ID, &rules::ArgRef::Arg(events::Attack::ATTACKER), &rules::ArgRef::Arg(events::Attack::ATTACKER));
    } else {
        pairs_skipped = pairs_skipped.saturating_add(1);
    }
    if answers.eval(&rules::land_play_available(rules::ArgRef::Arg(events::Play::PLAYER)), &play, None) {
        let _ = facts.add(datalog::Solver::LAND_PLAY_AVAILABLE, vec![Value::Entity(player.to_bits())]);
    }
    let Ok(found) = answers.entities.get(card) else { return (pairs_run, pairs_skipped); };
    let Some(in_zone) = found.get::<zones::InZone>() else { return (pairs_run, pairs_skipped); };
    for (index, ability) in answers.activated_abilities(card).iter().enumerate() {
        let (activation_cost, ability_zone, only_if) = match ability {
            abilities::ActivatedAbility::Mana { cost, zone, .. } => (cost, *zone, None),
            abilities::ActivatedAbility::Effect { cost, zone, instructions, .. } => (cost, *zone, instructions.only_if.as_ref()),
        };
        if !answers.zones.contains(ability_zone, **in_zone) { continue; }
        let Ok(ability_index) = u32::try_from(index) else { continue; };
        let activate = events::Activate { permanent: card, player, permanent_symbols: u32::from(activation_cost.permanent().is_some()), ability: ability_index };
        let consulted = answers.consulted_entities(&activate);
        if consulted.iter().any(|(_, entity)| activate_holders.contains(entity)) {
            pairs_run = pairs_run.saturating_add(1);
            datalog::Solver::pair_facts_for(answers, modifications, facts, &activate, card, *player, *events::Activate::ID, &rules::ArgRef::Arg(events::Activate::PERMANENT), &rules::ArgRef::Arg(events::Activate::PLAYER));
        } else {
            pairs_skipped = pairs_skipped.saturating_add(1);
        }
        datalog::Solver::add_untranslated_only_if_violation(answers, facts, card, player, &activate, ability_index, only_if);
    }
    (pairs_run, pairs_skipped)
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::datalog;
    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use frogmyr::Facts;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use super::pair_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            let holders = datalog::Solver::rule_change_holders(
                &answers.rules,
                &rules::ModificationsCache::new(&answers.rules),
            );
            let play_holders = holders.for_event::<events::Play>();
            let cast_holders = holders.for_event::<events::Cast>();
            let attack_holders = holders.for_event::<events::Attack>();
            let activate_holders = holders.for_event::<events::Activate>();
            let (pairs_run, pairs_skipped) = pair_facts(
                &answers.rules,
                &rules::ModificationsCache::new(&answers.rules),
                &mut facts,
                *forest,
                players::PlayerId(*p1),
                &play_holders,
                &cast_holders,
                &attack_holders,
                &activate_holders,
            );
            assert!(facts.contains(
                &datalog::Solver::LAND_PLAY_AVAILABLE,
                &[Value::Entity(players::PlayerId(*p1).to_bits())]
            ));
            let waived: Vec<&Vec<Value>> = facts.matching(
                &datalog::Solver::WAIVED,
                &[
                    Term::Val(Value::Sym(*events::Play::ID)),
                    Term::Val(Value::Entity(forest.to_bits())),
                    Term::Val(Value::Entity(players::PlayerId(*p1).to_bits())),
                    Term::Var("I"),
                ],
            );
            let expected: Vec<&Vec<Value>> = Vec::new();
            assert_eq!(waived, expected);
            assert_eq!(pairs_run + pairs_skipped, 3);
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn waived_facts_carry_the_full_event_id() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            let holders = datalog::Solver::rule_change_holders(
                &answers.rules,
                &rules::ModificationsCache::new(&answers.rules),
            );
            let play_holders = holders.for_event::<events::Play>();
            let cast_holders = holders.for_event::<events::Cast>();
            let attack_holders = holders.for_event::<events::Attack>();
            let activate_holders = holders.for_event::<events::Activate>();
            pair_facts(
                &answers.rules,
                &rules::ModificationsCache::new(&answers.rules),
                &mut facts,
                *forest,
                players::PlayerId(*p1),
                &play_holders,
                &cast_holders,
                &attack_holders,
                &activate_holders,
            );
            for row in facts.matching(
                &datalog::Solver::WAIVED,
                &[
                    Term::Var("E"),
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var(datalog::Solver::Y_VAR),
                    Term::Var("I"),
                ],
            ) {
                assert!(
                    row[0] == Value::Sym(*events::Play::ID)
                        || row[0] == Value::Sym(*events::Cast::ID)
                        || row[0] == Value::Sym(*events::Attack::ID)
                );
            }
        })
        .unwrap();
        Ok(())
    }
}
