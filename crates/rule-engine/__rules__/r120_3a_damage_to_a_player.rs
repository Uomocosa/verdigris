use crate::events;
use bevy::prelude::{Commands, MessageReader, MessageWriter, ResMut};

use crate::Attempt;
use crate::LOSES_LIFE;
use crate::May;
use crate::Resolve;
use crate::StateBasedActionsPerformed;
use crate::players;
use crate::rules;
use crate::rules::traits::then_announce_ext::ThenAnnounceExt;

/// 120.3a Damage dealt to a player by a source without infect causes that player to lose that much
/// life.
///
/// # See also
///
/// 702.90b Damage dealt to a player by a source with infect doesn’t cause that player to lose life.
/// Rather, it causes that source’s controller to give the player that many poison counters. See
/// rule 120.3.
pub fn r120_3a_damage_to_a_player(
    mut damage_dealt: MessageReader<Resolve<events::DealDamage>>,
    mut life_lost: MessageWriter<Attempt<events::LoseLife>>,
    mut commands: Commands,
    mut asks: MessageWriter<May<events::DealDamage>>,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    players: players::Players,
    answers: rules::Rules,
) {
    for event in damage_dealt.read() {
        let affected_players = players.affected_by(&**event);
        if affected_players.is_empty() {
            continue;
        }
        match answers.replaced(LOSES_LIFE, &**event) {
            Some(then) => then.announce(
                &**event,
                &answers,
                &mut commands,
                &mut asks,
                &mut state_based_actions_performed,
            ),
            None => {
                for player in affected_players {
                    life_lost.write(Attempt(events::LoseLife {
                        player: player.id,
                        amount: event.amount,
                    }));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::counters;
    use crate::damage;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn damage_does_not_make_a_player_who_cant_lose_life_lose_any() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([TEST_CANT_LOSE_LIFE]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 20);
        Ok(())
    }

    #[test]
    fn infect_damage_gives_poison_counters_instead_of_losing_life() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([PLAGUE_STINGER, PLAGUE_STINGER]),
            P2.battlefield([GRIZZLY_BEARS, GIANT_SPIDER, FOREST]).hand([BATTLEGROWTH]),
        ]);
        let [stinger_1, stinger_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(PLAGUE_STINGER)?;
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [battlegrowth] = game.player(p2).cards_in(HAND).exactly::<1>(BATTLEGROWTH)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([stinger_1, stinger_2]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.declare_blockers([(spider, stinger_1)]),
        ])?;
        game.play([
            p2.activate_ability(forest.ability())
                .cast(battlegrowth)
                .targeting(spider)
                .pass_priority(),
            p1.pass_priority(),
        ])?;
        let mut plus_one = counters::Counters::default();
        plus_one.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(spider), Some(plus_one));
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 20);
        let mut expected = counters::Counters::default();
        expected.add(counters::POISON, 1);
        assert_eq!(game.get::<counters::Counters>(p2), Some(expected));
        assert_eq!(
            game.get::<counters::Counters>(spider),
            Some(counters::Counters::default())
        );
        assert_eq!(game.get::<damage::Damage>(spider), Some(damage::Damage(0)));
        Ok(())
    }
}
