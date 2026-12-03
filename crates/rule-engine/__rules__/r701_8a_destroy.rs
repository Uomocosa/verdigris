use crate::events;
use bevy::prelude::{MessageReader, MessageWriter, Query, With};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use vocabulary::logic::event::Event;

/// 701.8a To destroy a permanent, move it from the battlefield to its owner’s graveyard.
///
/// # See also
///
/// 701.8b The only ways a permanent can be destroyed are as a result of an effect that uses the
/// word “destroy” or as a result of the state-based actions that check for lethal damage (see rule
/// 704.5g) or damage from a source with deathtouch (see rule 704.5h). If a permanent is put into
/// its owner’s graveyard for any other reason, it hasn’t been “destroyed.”
///
/// 701.8c A regeneration effect replaces a destruction event. See rule 701.19, “Regenerate.”
///
/// 702.12b A permanent with indestructible can’t be destroyed. Such permanents aren’t destroyed by
/// lethal damage, and they ignore the state-based action that checks for lethal damage (see rule
/// 704.5g).
///
/// # Notes
///
/// Known gap: `Did<Destroy>` is written when this system announces the burial, not when the
/// permanent actually reaches the graveyard. 701.8a To destroy a permanent, move it from the
/// battlefield to its owner’s graveyard. 614.6. If an event is replaced, it never happens. A
/// modified event occurs instead, which may in turn trigger abilities. Note that the modified event
/// may contain instructions that can’t be carried out, in which case the impossible instruction is
/// simply ignored. With Leyline of the Void in play, Leyline’s replacement exiles an opponent’s
/// destroyed permanent instead of burying it, but a `Did<Destroy>` row is still recorded. Awaiting
/// the user’s decision on which CR event the row belongs to.
pub fn r701_8a_destroy(
    mut destructions: MessageReader<Resolve<events::Destroy>>,
    mut moves_to_graveyard: MessageWriter<Attempt<events::PutIntoGraveyard>>,
    mut did_destructions: MessageWriter<Did<events::Destroy>>,
    permanents: Query<(), With<cards::OnBattlefield>>,
) {
    for destruction in destructions.read() {
        if permanents.get(destruction.permanent).is_err() {
            continue;
        }
        moves_to_graveyard.write(Attempt(events::PutIntoGraveyard {
            object: destruction.permanent,
            cause: events::Destroy::ID,
        }));
        did_destructions.write(Did(**destruction));
    }
}

#[cfg(test)]
mod tests {
    use crate::EXILE;
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn survives_murder() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MURDER]).mana_pool(mana![1, B, B]),
            P2.battlefield([DARKSTEEL_MYR]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        game.play([
            p1.cast(murder).targeting(myr).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.card(myr).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(murder).to(GRAVEYARD).of(p1));
        assert!(game.player(p2).cards_in(BATTLEFIELD).has(DARKSTEEL_MYR));
        assert!(
            game.did_rows::<events::Destroy>()
                .iter()
                .all(|row| row.value != frogmyr::Value::Entity((*myr).to_bits()))
        );
        Ok(())
    }

    #[test]
    fn survives_lethal_damage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([DARKSTEEL_MYR]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        game.play([
            p1.cast(bolt).targeting(myr).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.card(myr).is_in(BATTLEFIELD).of(p2));
        assert_eq!(game.damage(myr), 3);
        Ok(())
    }

    #[test]
    fn survives_doom_blade() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE]).mana_pool(mana![1, B]),
            P2.battlefield([DARKSTEEL_MYR]),
        ]);
        let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        game.play([
            p1.cast(blade).targeting(myr).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.card(myr).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(blade).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    #[ignore = "needs a CR 614.6 decision: Did<Destroy> is written before Leyline of the Void replaces the burial with exile"]
    fn leyline_of_the_void_exiles_the_destroyed_creature_that_still_records_did_destroy()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MURDER]).mana_pool(mana![1, B, B]).battlefield([LEYLINE_OF_THE_VOID]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(bears).to(EXILE).of(p2));
        assert!(!game.card(bears).is_in(GRAVEYARD).of(p2));
        assert!(
            game.did_rows::<events::Destroy>()
                .iter()
                .all(|row| row.value != frogmyr::Value::Entity((*bears).to_bits()))
        );
        Ok(())
    }

    #[test]
    fn safe_haven_stops_murder_from_destroying_the_protected_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MURDER]).mana_pool(mana![1, B, B]),
            P2.battlefield([TEST_SAFE_HAVEN, GRIZZLY_BEARS]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(murder).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
