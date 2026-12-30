use bevy::ecs::system::SystemState;
use bevy::prelude::Entity;
use bevy::prelude::Res;

use crate::actions;
use crate::cards;
use crate::datalog;
use crate::players;
use crate::testing;
use crate::zones;

pub fn cost_now(game: &mut testing::MockGame, card: Entity) -> Option<cards::Mana> {
    let mut states =
        SystemState::<(datalog::Answers, Res<actions::LegalActions>)>::new(game.app.world_mut());
    let (answers, _legal) = states.get(game.app.world()).ok()?;
    let definition = answers.rules.definitions.get(card).ok()?;
    if definition.type_line.types.contains(&cards::CardType::Land) {
        return None;
    }
    let in_zone = answers.rules.in_zone.get(card).ok()?;
    let (_, zone, owner) = answers.rules.zones.get(**in_zone).ok()?;
    if *zone != zones::ZoneName::Hand {
        return None;
    }
    let caster = owner.map_or_else(
        || players::PlayerId(card),
        |holder| players::PlayerId(***holder),
    );
    game.costs_now(&answers, caster, &[card]).get(&card).copied().flatten()
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cost;
    use crate::mana;
    use crate::testing::*;

    use super::cost_now;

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
        assert_eq!(
            cost_now(&mut game, *bolt),
            Some(cost![1, R]),
            "601.2f: Thalia increase applies in hand, nothing cast"
        );
        assert_eq!(
            (LIGHTNING_BOLT.definition)().cost,
            cost![R],
            "118.9c: the printed mana cost is unchanged"
        );
        assert_eq!(cost_now(&mut game, *forest), None, "a land has no cost now");
        assert!(game.player(p1).cards_in(HAND).has(LIGHTNING_BOLT));
        Ok(())
    }

    #[test]
    fn affinity_makes_a_hand_spell_cheaper() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER, ORNITHOPTER]).hand([FROGMITE]),
            P2,
        ]);
        let [_one, _two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ORNITHOPTER)?;
        let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        game.play([p1.pass_priority()])?;
        assert_eq!(
            cost_now(&mut game, *frogmite),
            Some(cost![2]),
            "601.2f: affinity for two artifacts reduces the cost by two"
        );
        assert_eq!((FROGMITE.definition)().cost, cost![4]);
        Ok(())
    }

    #[test]
    fn an_untouched_hand_spell_costs_its_printed_cost() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([GRIZZLY_BEARS, LIGHTNING_BOLT]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.pass_priority()])?;
        assert_eq!(cost_now(&mut game, *bears), Some(cost![1, G]));
        assert_eq!(cost_now(&mut game, *bolt), Some(cost![R]));
        Ok(())
    }
}
