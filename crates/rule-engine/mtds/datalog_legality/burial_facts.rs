use std::collections::BTreeMap;

use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality;
use crate::players;
use crate::rules;
use crate::zones;

pub fn burial_facts(answers: &rules::Rules, viewer: players::PlayerId, facts: &mut Facts) {
    let Ok(history) = answers.history.single() else {
        return;
    };
    let visible = legality::DatalogLegality::visible_entities(answers, viewer);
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
    let mut moved: BTreeMap<(u32, u32), (Option<Entity>, Option<Value>)> = BTreeMap::new();
    for row in &history.happened_rows {
        if row.event != *events::MoveToZone::ID {
            continue;
        }
        let (to, cause) = moved.entry((row.turn, row.seq)).or_default();
        if row.arg == *events::MoveToZone::TO
            && let Value::Entity(bits) = row.value
        {
            *to = Some(Entity::from_bits(bits));
        } else if row.arg == *events::MoveToZone::CAUSE {
            *cause = Some(row.value);
        }
    }
    for row in &history.happened_rows {
        if row.event != *events::MoveToZone::ID || row.arg != *events::MoveToZone::OBJECT {
            continue;
        }
        let Some((to, cause)) = moved.get(&(row.turn, row.seq)) else {
            continue;
        };
        let (Some(to), Some(cause)) = (to, cause) else {
            continue;
        };
        if !answers.zones.contains(zones::ZoneName::Graveyard, *to) {
            continue;
        }
        let Value::Entity(bits) = row.value else {
            continue;
        };
        if !visible.contains(&current_of(bits)) {
            continue;
        }
        let _ = facts.add(
            legality::DatalogLegality::DID_PUT_INTO_GRAVEYARD,
            vec![
                Value::Int(i64::from(row.turn)),
                Value::Int(i64::from(row.seq)),
                Value::Entity(bits),
                *cause,
            ],
        );
        let Some(definition) = answers.definitions.get(Entity::from_bits(bits)).ok() else {
            continue;
        };
        for card_type in &definition.type_line.types {
            let _ = facts.add(
                legality::DatalogLegality::CARD_TYPE,
                vec![
                    Value::Entity(bits),
                    Value::Sym(legality::DatalogLegality::card_type_name(*card_type)),
                ],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::legality;
    use crate::mana;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::*;
    use frogmyr::Facts;
    use frogmyr::Value;

    use super::burial_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(bears).end_turn(), p2.end_turn()])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            burial_facts(answers, p1.id, &mut facts);
            assert!(facts.contains(
                &legality::DatalogLegality::CARD_TYPE,
                &[Value::Entity(bears.to_bits()), Value::Sym("Creature")],
            ));
        })
        .unwrap();

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([UNSUMMON]).mana_pool(mana![U]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;
        game.play([
            p1.cast(unsummon).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(HAND).of(p1));
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            burial_facts(answers, p1.id, &mut facts);
            assert!(
                !facts.contains(
                    &legality::DatalogLegality::CARD_TYPE,
                    &[Value::Entity(bears.to_bits()), Value::Sym("Creature")],
                ),
                "only a card put into a graveyard is a buried card"
            );
        })
        .unwrap();
        Ok(())
    }
}
