use crate::events;
use bevy::prelude::{MessageReader, MessageWriter};

use crate::Did;
use crate::Resolve;

/// 120.3. Damage may have one or more of the following results, depending on whether the recipient
/// of the damage is a player or permanent, the characteristics of the damage’s source, and the
/// characteristics of the damage’s recipient (if it’s a permanent).
///
/// # See also
///
/// 120.8. If a source would deal 0 damage, it does not deal damage at all. That means abilities
/// that trigger on damage being dealt won’t trigger. It also means that replacement effects that
/// would increase the damage dealt by that source, or would have that source deal that damage to a
/// different object or player, have no event to replace, so they have no effect.
pub fn r120_3_damage_results(
    mut damage_dealt: MessageReader<Resolve<events::DealDamage>>,
    mut did_damage: MessageWriter<Did<events::DealDamage>>,
) {
    did_damage.write_batch(damage_dealt.read().map(|dealt| Did(**dealt)));
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::counters;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn damage_is_announced_so_a_damage_trigger_fires() -> TestResult {
        const BILIOUS_SKULLDWELLER: Card =
            Card::from_reference(vocabulary::testing::BILIOUS_SKULLDWELLER);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SCROLL_THIEF, BILIOUS_SKULLDWELLER, TEST_DOUBLE_TOXIC]),
            P2,
        ]);
        let [thief] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SCROLL_THIEF)?;
        let [skulldweller] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BILIOUS_SKULLDWELLER)?;
        let [double] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_DOUBLE_TOXIC)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([thief, skulldweller, double]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 17);
        assert!(game.trigger_sources().contains(&thief.into()));
        let mut expected = counters::Counters::default();
        expected.add(counters::POISON, 3);
        assert_eq!(game.get::<counters::Counters>(p2), Some(expected));
        Ok(())
    }

    #[test]
    fn lifelink_gains_life_even_when_source_dies() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CHILD_OF_NIGHT]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [vampire] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHILD_OF_NIGHT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([vampire]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(bears, vampire)])])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.life(p1), 22);
        assert!(game.moved(vampire).to(GRAVEYARD).of(p1));
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn lifelink_combat_damage_gains_its_controller_that_much_life() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CHILD_OF_NIGHT]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [vampire] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHILD_OF_NIGHT)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([vampire]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 18);
        assert_eq!(game.life(p1), 22);
        Ok(())
    }

    #[test]
    fn a_player_who_cant_gain_life_gains_none_from_lifelink() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CHILD_OF_NIGHT, TEST_CANT_DISCARD]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [vampire] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHILD_OF_NIGHT)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([vampire]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 18);
        assert_eq!(game.life(p1), 20);
        Ok(())
    }
}
