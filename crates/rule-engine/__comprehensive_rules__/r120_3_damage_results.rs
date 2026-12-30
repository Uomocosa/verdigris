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
///
/// # Notes
///
/// Damage dealt to a battle is not modelled: 120.3h says “Damage dealt to a battle causes that
/// many defense counters to be removed from that battle.” There is no battle card type, so no
/// battle exists to take damage or be an “any target” choice (115.4). Needs a `Battle` card
/// type first; no test can reach a battle until then.
pub fn r120_3_damage_results(
    mut damage_dealt: MessageReader<Resolve<events::DealDamage>>,
    mut did_damage: MessageWriter<Did<events::DealDamage>>,
) {
    did_damage.write_batch(damage_dealt.read().map(|dealt| Did(**dealt)));
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;

    use crate::counters;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn damage_is_announced_so_a_damage_trigger_fires() -> TestResult {
        const BILIOUS_SKULLDWELLER: Card =
            Card::from_reference(magic_vocabulary::testing::BILIOUS_SKULLDWELLER);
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
}
