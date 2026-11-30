use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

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
    for row in &history.happened_rows {
        if row.event != *events::PutIntoGraveyard::ID
            || row.arg != *events::PutIntoGraveyard::OBJECT
        {
            continue;
        }
        let Value::Entity(bits) = row.value else {
            continue;
        };
        if !visible.contains(&current_of(bits)) {
            continue;
        }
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
        Ok(())
    }
}
