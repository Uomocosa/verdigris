use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Value;
use vocabulary::terms;

use crate::abilities;
use crate::cards;
use crate::legality;
use crate::rules;
use crate::zones;

pub fn activation_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {
    let Ok(found) = answers.entities.get(entity) else {
        return;
    };
    let Some(definition) = found.get::<cards::CardDefinition>() else {
        return;
    };
    let Some(in_zone) = found.get::<zones::InZone>() else {
        return;
    };
    for (index, ability) in
        legality::DatalogLegality::ordered_activated_abilities(definition).iter().enumerate()
    {
        let (cost, zone, timing, is_mana_ability, limit) = match ability {
            abilities::ActivatedAbility::Mana {
                cost, zone, timing, ..
            } => (
                cost,
                *zone,
                *timing,
                true,
                terms::ActivationLimit::Unlimited,
            ),
            abilities::ActivatedAbility::Effect {
                cost,
                zone,
                timing,
                instructions,
                ..
            } => (cost, *zone, *timing, false, instructions.limit),
        };
        if !answers.zones.contains(zone, **in_zone) {
            continue;
        }
        let Ok(ability_index) = u32::try_from(index) else {
            continue;
        };
        let ability_value = Value::Int(i64::from(ability_index));
        let card = Value::Entity(entity.to_bits());
        let _ = facts.add(
            legality::DatalogLegality::ACTIVATED_ABILITY,
            vec![card, ability_value],
        );
        if is_mana_ability {
            let _ = facts.add(
                legality::DatalogLegality::ACTIVATION_IS_MANA_ABILITY,
                vec![card, ability_value],
            );
        }
        let permanent_symbols = u32::from(cost.permanent.is_some());
        let _ = facts.add(
            legality::DatalogLegality::ACTIVATION_PERMANENT_SYMBOLS,
            vec![
                card,
                ability_value,
                Value::Int(i64::from(permanent_symbols)),
            ],
        );
        if let Some(permanent) = cost.permanent {
            let kind = match permanent {
                abilities::PermanentActivation::Tap => "tap",
                abilities::PermanentActivation::Untap => "untap",
            };
            let _ = facts.add(
                legality::DatalogLegality::ACTIVATION_PERMANENT_KIND,
                vec![card, ability_value, Value::Sym(kind)],
            );
        }
        let timing_symbol = match timing {
            abilities::Timing::Instant => "Instant",
            abilities::Timing::Sorcery => "Sorcery",
        };
        let _ = facts.add(
            legality::DatalogLegality::ACTIVATION_TIMING,
            vec![card, ability_value, Value::Sym(timing_symbol)],
        );
        let limit_symbol = match limit {
            terms::ActivationLimit::Unlimited => None,
            terms::ActivationLimit::OnceEachTurn => Some("once_each_turn"),
            terms::ActivationLimit::Once => Some("once"),
        };
        if let Some(limit_symbol) = limit_symbol {
            let _ = facts.add(
                legality::DatalogLegality::ACTIVATION_LIMIT,
                vec![card, ability_value, Value::Sym(limit_symbol)],
            );
        }
        let _ = facts.add(
            legality::DatalogLegality::ACTIVATION_ZONE,
            vec![
                card,
                ability_value,
                Value::Sym(legality::DatalogLegality::zone_name(zone)),
            ],
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::legality;
    use crate::testing::DISOWNED_ANCESTOR;
    use crate::testing::LLANOWAR_ELVES;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::STEELING_STANCE;
    use crate::testing::TestResult;
    use frogmyr::Facts;
    use frogmyr::Value;

    use super::activation_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([DISOWNED_ANCESTOR]), P2]);
        let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            activation_facts(answers, &mut facts, *ancestor);
            let card = Value::Entity(ancestor.to_bits());
            let zero = Value::Int(0);
            assert!(facts.contains(&legality::DatalogLegality::ACTIVATED_ABILITY, &[card, zero]));
            assert!(facts.contains(
                &legality::DatalogLegality::ACTIVATION_PERMANENT_SYMBOLS,
                &[card, zero, Value::Int(1)]
            ));
            assert!(facts.contains(
                &legality::DatalogLegality::ACTIVATION_TIMING,
                &[card, zero, Value::Sym("Sorcery")]
            ));
            assert!(facts.contains(
                &legality::DatalogLegality::ACTIVATION_PERMANENT_KIND,
                &[card, zero, Value::Sym("tap")]
            ));
            assert!(facts.contains(
                &legality::DatalogLegality::ACTIVATION_ZONE,
                &[card, zero, Value::Sym("Battlefield")]
            ));
            assert!(
                !facts.contains(
                    &legality::DatalogLegality::ACTIVATION_IS_MANA_ABILITY,
                    &[card, zero]
                ),
                "outlast is an effect ability, not a mana ability"
            );
            assert!(
                facts
                    .matching(
                        &legality::DatalogLegality::ACTIVATION_LIMIT,
                        &[
                            frogmyr::Term::Val(card),
                            frogmyr::Term::Val(zero),
                            frogmyr::Term::Var("L")
                        ],
                    )
                    .is_empty(),
                "outlast prints no use limit"
            );
        })
        .unwrap();
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([LLANOWAR_ELVES]), P2]);
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            activation_facts(answers, &mut facts, *elf);
            assert!(facts.contains(
                &legality::DatalogLegality::ACTIVATION_IS_MANA_ABILITY,
                &[Value::Entity(elf.to_bits()), Value::Int(0)]
            ));
        })
        .unwrap();
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([STEELING_STANCE]), P2]);
        let [stance] = game.player(p1).cards_in(HAND).exactly::<1>(STEELING_STANCE)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            activation_facts(answers, &mut facts, *stance);
            assert!(facts.contains(
                &legality::DatalogLegality::ACTIVATION_LIMIT,
                &[
                    Value::Entity(stance.to_bits()),
                    Value::Int(0),
                    Value::Sym("once_each_turn")
                ]
            ));
        })
        .unwrap();
        Ok(())
    }
}
