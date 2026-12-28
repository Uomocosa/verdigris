use bevy::prelude::{Commands, MessageReader, MessageWriter};

use crate::Did;
use crate::Resolve;
use crate::damage;
use crate::events;

/// 120.6. Damage marked on a creature remains until the cleanup step, even if that permanent stops
/// being a creature. If the total damage marked on a creature is greater than or equal to its
/// toughness, that creature has been dealt lethal damage and is destroyed as a state-based action
/// (see rule 704). All damage marked on a permanent is removed when it regenerates (see rule
/// 701.19, “Regenerate”) and during the cleanup step (see rule 514.2).
///
/// # Notes
///
/// 120.6's “All damage marked on a permanent is removed when it regenerates … and during the
/// cleanup step” is still written directly by regeneration and cleanup; moving those two onto this
/// event is a follow-up refactor.
pub fn r120_6_remove_damage(
    mut removals: MessageReader<Resolve<events::RemoveDamage>>,
    mut did_removals: MessageWriter<Did<events::RemoveDamage>>,
    mut commands: Commands,
) {
    for removal in removals.read() {
        bevy::log::trace!(target: "verdigris::120.6", ?removal, "remove damage");
        commands.entity(removal.permanent).insert(damage::Damage(0));
        did_removals.write(Did(**removal));
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn umbra_armor_removes_all_damage_when_it_replaces_a_destroy() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MURDER]).mana_pool(mana![1, B, B]),
            P2.active().hand([HYENA_UMBRA]).mana_pool(mana![W]).battlefield([GRIZZLY_BEARS]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [umbra] = game.player(p2).cards_in(HAND).exactly::<1>(HYENA_UMBRA)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p2.cast(umbra).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(umbra).to(BATTLEFIELD).of(p2));
        let [aura] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(HYENA_UMBRA)?;

        game.play([
            p2.pass_priority(),
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(aura).to(GRAVEYARD).of(p2));
        assert!(
            game.did_rows::<events::Destroy>()
                .iter()
                .all(|row| { row.value != frogmyr::Value::Entity((*bears).to_bits()) })
        );
        assert!(
            game.did_rows::<events::RemoveDamage>()
                .iter()
                .any(|row| { row.value == frogmyr::Value::Entity((*bears).to_bits()) })
        );
        assert_eq!(game.damage(bears), 0);

        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.active().hand([HYENA_UMBRA]).mana_pool(mana![W]).battlefield([GRIZZLY_BEARS]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [umbra] = game.player(p2).cards_in(HAND).exactly::<1>(HYENA_UMBRA)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p2.cast(umbra).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        let [aura] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(HYENA_UMBRA)?;
        game.play([
            p2.pass_priority(),
            p1.cast(bolt).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        assert_eq!(game.damage(bears), 0);
        assert!(game.moved(aura).to(GRAVEYARD).of(p2));
        assert!(
            game.did_rows::<events::RemoveDamage>()
                .iter()
                .any(|row| { row.value == frogmyr::Value::Entity((*bears).to_bits()) })
        );
        Ok(())
    }
}
