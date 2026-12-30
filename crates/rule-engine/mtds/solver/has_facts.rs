use bevy::prelude::Entity;

use magic_vocabulary::logic::ComponentIdentity;

use crate::cards;
use crate::rules;
use frogmyr::Facts;
use frogmyr::Value;

use crate::datalog;

pub fn has_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {
    if let Ok(found) = answers.entities.get(entity) {
        for state in datalog::DATALOG_STATES {
            if *state == cards::Attacking::ID {
                continue;
            }
            if rules::ComponentTable::has(*state, &found) {
                let _ = facts.add(
                    datalog::HAS,
                    vec![Value::Entity(entity.to_bits()), Value::Sym(**state)],
                );
            }
        }
        if found.get::<cards::CardDefinition>().is_some() {
            let _ = facts.add(
                datalog::HAS,
                vec![
                    Value::Entity(entity.to_bits()),
                    Value::Sym(*cards::CardDefinition::ID),
                ],
            );
        }
        if !found.contains::<cards::PhasedOut>()
            && let Some(cards::Attacking(player)) = found.get::<cards::Attacking>()
        {
            let _ = facts.add(
                datalog::ATTACKING_PLAYER,
                vec![
                    Value::Entity(entity.to_bits()),
                    Value::Entity(player.to_bits()),
                ],
            );
            let _ = facts.add(
                datalog::HAS,
                vec![
                    Value::Entity(entity.to_bits()),
                    Value::Sym(*cards::Attacking::ID),
                ],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::ComponentIdentity;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::datalog;
    use crate::mana;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::RAISE_THE_ALARM;
    use crate::testing::SOLDIER_TOKEN;
    use crate::testing::TestResult;
    use crate::testing::WALKING_CORPSE;
    use crate::turns;
    use frogmyr::Facts;
    use frogmyr::Value;

    use super::has_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            has_facts(&answers.rules, &mut facts, *bears);
            assert!(facts.contains(
                &datalog::HAS,
                &[
                    Value::Entity(bears.to_bits()),
                    Value::Sym(*cards::Creature::ID)
                ]
            ));
            assert!(facts.contains(
                &datalog::HAS,
                &[
                    Value::Entity(bears.to_bits()),
                    Value::Sym(*cards::OnBattlefield::ID)
                ]
            ));
            assert!(facts.contains(
                &datalog::HAS,
                &[
                    Value::Entity(bears.to_bits()),
                    Value::Sym(*cards::CardDefinition::ID)
                ]
            ));
            assert!(!facts.contains(
                &datalog::HAS,
                &[
                    Value::Entity(bears.to_bits()),
                    Value::Sym(*cards::Tapped::ID)
                ]
            ));
            assert!(!facts.contains(
                &datalog::HAS,
                &[
                    Value::Entity(bears.to_bits()),
                    Value::Sym(*cards::SummoningSick::ID)
                ]
            ));
        })
        .unwrap();
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            has_facts(&answers.rules, &mut facts, *bears);
            assert!(facts.contains(
                &datalog::HAS,
                &[
                    Value::Entity(bears.to_bits()),
                    Value::Sym(*cards::Attacking::ID)
                ]
            ));
        })
        .unwrap();
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([RAISE_THE_ALARM]).mana_pool(mana![1, W]), P2]);
        let [raise_the_alarm] = game.player(p1).cards_in(HAND).exactly::<1>(RAISE_THE_ALARM)?;
        game.play([p1.cast(raise_the_alarm).pass_priority(), p2.pass_priority()])?;
        let [soldier, _] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SOLDIER_TOKEN)?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            has_facts(&answers.rules, &mut facts, *soldier);
            assert!(facts.contains(
                &datalog::HAS,
                &[
                    Value::Entity(soldier.to_bits()),
                    Value::Sym(*cards::Token::ID)
                ]
            ));
            assert!(!facts.contains(
                &datalog::HAS,
                &[
                    Value::Entity(soldier.to_bits()),
                    Value::Sym(*cards::Attacking::ID)
                ]
            ));
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn summoning_sickness_is_visible_without_an_attack_snapshot() {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([WALKING_CORPSE]).mana_pool(mana![1, B]), P2]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE).unwrap();
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()]).unwrap();
        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE).unwrap();
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            has_facts(&answers.rules, &mut facts, *corpse_on_battlefield);
            assert!(facts.contains(
                &datalog::HAS,
                &[
                    Value::Entity(corpse_on_battlefield.to_bits()),
                    Value::Sym(*cards::SummoningSick::ID),
                ]
            ));
        })
        .unwrap();
    }
}
