use std::collections::BTreeMap;

use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Rel;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::legality;
use crate::players;
use crate::rules;
use crate::zones;

pub fn history_facts(answers: &rules::Rules, viewer: players::PlayerId, facts: &mut Facts) {
    let Ok(history) = answers.history.single() else {
        return;
    };
    let visible = legality::DatalogLegality::visible_entities(answers, viewer);
    let in_game = answers.players_in_game(rules::Players::All, Some(viewer));
    let current_of = |bits: u64| -> Entity {
        let mut entity = Entity::from_bits(bits);
        while let Ok(found) = answers.entities.get(entity) {
            let Some(left) = found.get::<zones::LeftZone>().copied() else {
                break;
            };
            entity = *left;
        }
        entity
    };
    let mut grouped: BTreeMap<(u32, u32, &str), BTreeMap<&str, Value>> = BTreeMap::new();
    for row in &history.happened_rows {
        if let Value::Entity(bits) = row.value {
            let known = in_game.iter().any(|player| player.to_bits() == bits);
            if !known && !visible.contains(&current_of(bits)) {
                continue;
            }
        }
        let _ = facts.add(
            legality::DatalogLegality::HAPPENED,
            vec![
                Value::Int(i64::from(row.turn)),
                Value::Int(i64::from(row.seq)),
                Value::Sym(row.event),
                Value::Sym(row.arg),
                row.value,
            ],
        );
        grouped.entry((row.turn, row.seq, row.event)).or_default().insert(row.arg, row.value);
    }
    for row in &history.was_rows {
        if !visible.contains(&current_of(row.entity)) {
            continue;
        }
        let _ = facts.add(
            legality::DatalogLegality::WAS,
            vec![
                Value::Int(i64::from(row.seq)),
                Value::Entity(row.entity),
                Value::Sym(row.characteristic),
                row.value,
            ],
        );
    }
    let views: [(&str, Rel, &[&str]); 5] = [
        (
            *events::Cast::ID,
            legality::DatalogLegality::DID_CAST,
            &[*events::Cast::SPELL, *events::Cast::CASTER],
        ),
        (
            *events::Play::ID,
            legality::DatalogLegality::DID_PLAY,
            &[*events::Play::CARD, *events::Play::PLAYER],
        ),
        (
            *events::Attack::ID,
            legality::DatalogLegality::DID_ATTACK,
            &[*events::Attack::ATTACKER],
        ),
        (
            *events::DeclareBlocker::ID,
            legality::DatalogLegality::DID_DECLARE_BLOCKER,
            &[
                *events::DeclareBlocker::BLOCKER,
                *events::DeclareBlocker::ATTACKER,
            ],
        ),
        (
            *events::PutIntoGraveyard::ID,
            legality::DatalogLegality::DID_PUT_INTO_GRAVEYARD,
            &[
                *events::PutIntoGraveyard::OBJECT,
                *events::PutIntoGraveyard::CAUSE,
            ],
        ),
    ];
    for ((turn, seq, event), argued) in &grouped {
        for (id, rel, arg_names) in views {
            if *event != id {
                continue;
            }
            let mut values = vec![Value::Int(i64::from(*turn)), Value::Int(i64::from(*seq))];
            for arg in arg_names {
                let Some(value) = argued.get(arg) else {
                    break;
                };
                values.push(*value);
            }
            if values.len() == arg_names.len().saturating_add(2) {
                let _ = facts.add(rel, values);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::events;
    use crate::legality;
    use crate::testing::*;
    use crate::turns;
    use frogmyr::Facts;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::rules::traits::event::Event;

    use super::history_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        assert!(game.is_attacking(bears));
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            history_facts(answers, p1.id, &mut facts);
            let happened = facts.matching(
                &legality::DatalogLegality::HAPPENED,
                &[
                    Term::Val(Value::Int(1)),
                    Term::Var("S"),
                    Term::Val(Value::Sym(*events::Attack::ID)),
                    Term::Var("A"),
                    Term::Var("V"),
                ],
            );
            assert_eq!(happened.len(), 1);
            let attacks = facts.matching(
                &legality::DatalogLegality::DID_ATTACK,
                &[
                    Term::Val(Value::Int(1)),
                    Term::Var("S"),
                    Term::Val(Value::Entity(bears.to_bits())),
                ],
            );
            assert_eq!(attacks.len(), 1);
        })
        .unwrap();
        Ok(())
    }
}
