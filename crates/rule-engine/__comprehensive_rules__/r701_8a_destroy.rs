use crate::events;
use crate::zones;
use std::collections::BTreeSet;

use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, With};

use crate::Did;
use crate::Resolve;
use crate::cards;
use magic_vocabulary::logic::event::Event;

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
/// Two destructions of one permanent in one pass (lethal damage and deathtouch damage checked
/// in the same state-based pass, 704.3) are one destruction: the second finds the permanent
/// already gone and is skipped.
///
/// `Did<Destroy>` is written here, at the burial announcement: 701.8b makes a destroy a matter of
/// cause, not destination — an effect that uses “destroy” (or lethal damage) destroys the
/// permanent, while “If a permanent is put into its owner’s graveyard for any other reason, it
/// hasn’t been “destroyed.”” Leyline of the Void replaces the burial only: 614.6 “If an event is
/// replaced, it never happens. A modified event occurs instead” — the modified event is the same
/// destruction, with exile as its destination. 700.4 “dies” means “is put into a graveyard from the
/// battlefield”, so an exiled permanent does not die.
pub fn r701_8a_destroy(
    mut destructions: MessageReader<Resolve<events::Destroy>>,
    mut moves_to_graveyard: zones::MoveAnnouncer,
    mut did_destructions: MessageWriter<Did<events::Destroy>>,
    permanents: Query<(), With<cards::OnBattlefield>>,
) {
    let mut destroyed: BTreeSet<Entity> = BTreeSet::new();
    for destruction in destructions.read() {
        if permanents.get(destruction.permanent).is_err()
            || !destroyed.insert(destruction.permanent)
        {
            continue;
        }
        moves_to_graveyard.to_graveyard(destruction.permanent, events::Destroy::ID);
        did_destructions.write(Did(**destruction));
    }
}

#[cfg(test)]
mod tests {
    use crate::EXILE;
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND, LIBRARY};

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
    fn leyline_of_the_void_exiles_the_destroyed_creature_that_still_records_did_destroy()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MURDER]).mana_pool(mana![1, B, B]).battlefield([LEYLINE_OF_THE_VOID]),
            P2.battlefield([SPORE_CRAWLER]).library([LIGHTNING_BOLT]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [crawler] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SPORE_CRAWLER)?;
        game.play([
            p1.cast(murder).targeting(crawler).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(crawler).to(EXILE).of(p2));
        assert!(!game.card(crawler).is_in(GRAVEYARD).of(p2));
        assert!(
            game.did_rows::<events::Destroy>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Entity((*crawler).to_bits()))
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.player(p2).cards_in(LIBRARY).has(LIGHTNING_BOLT));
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
