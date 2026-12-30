use std::collections::BTreeMap;

use bevy::ecs::system::SystemState;
use bevy::prelude::Entity;
use bevy::prelude::Res;

use crate::actions;
use crate::cards;
use crate::datalog;
use crate::testing;
use crate::zones;

pub fn hand_costs_now(
    game: &mut testing::MockGame,
    player: testing::TestPlayer,
) -> BTreeMap<Entity, Option<cards::Mana>> {
    let mut states =
        SystemState::<(datalog::Answers, Res<actions::LegalActions>)>::new(game.app.world_mut());
    let Ok((answers, _legal)) = states.get(game.app.world()) else {
        return BTreeMap::new();
    };
    let Some(hand) = game.zone_entity(player, zones::ZoneName::Hand) else {
        return BTreeMap::new();
    };
    let mut cards: Vec<Entity> = Vec::new();
    for entity in answers.rules.entities.iter() {
        let id = entity.id();
        if answers.rules.definitions.get(id).is_err() {
            continue;
        }
        let in_hand = answers.rules.in_zone.get(id).is_ok_and(|in_zone| **in_zone == hand);
        if in_hand {
            cards.push(id);
        }
    }
    game.costs_now(&answers, player.id, &cards)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cost;
    use crate::mana;
    use crate::testing::*;

    use super::hand_costs_now;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2,
        ]);
        let [_thalia] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.pass_priority()])?;
        assert_eq!(
            hand_costs_now(&mut game, p1).get(&*bolt),
            Some(&Some(cost![1, R]))
        );
        assert!(
            game.player(p1).cards_in(HAND).has(LIGHTNING_BOLT),
            "nothing was cast"
        );
        Ok(())
    }

    #[test]
    fn only_the_affected_card_in_hand_costs_more() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN]).hand([LIGHTNING_BOLT, GRIZZLY_BEARS]),
            P2,
        ]);
        let [_thalia] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.pass_priority()])?;
        let costs = hand_costs_now(&mut game, p1);
        assert_eq!(
            costs.get(&*bolt),
            Some(&Some(cost![1, R])),
            "601.2f: Thalia's increase applies to the noncreature spell"
        );
        assert_eq!(
            costs.get(&*bears),
            Some(&Some(cost![1, G])),
            "the creature spell in the same hand keeps its printed cost"
        );
        Ok(())
    }
}
