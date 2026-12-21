use std::collections::BTreeSet;

use bevy::prelude::{Commands, Entity, Query, With};

use crate::cards;
use crate::players;

type PairedCreature<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static cards::PairedWith>,
        Option<&'static cards::Controller>,
    ),
    (With<cards::Creature>, With<cards::OnBattlefield>),
>;

/// 702.95e A paired creature becomes unpaired if any of the following occur: another player gains
/// control of it or the creature it’s paired with; it or the creature it’s paired with stops being
/// a creature; or it or the creature it’s paired with leaves the battlefield.
///
/// # Notes
///
/// This runs in the settle pass after triggered abilities are noticed, so a creature that left
/// the battlefield keeps its last-known information for look-back triggers (603.6c) before the
/// pair is ended. "Stops being a creature" is the same check on the derived `Creature`
/// marker; no fixture turns a paired creature into a noncreature yet, so that clause has no
/// test of its own. A pair that ended does not form again by itself when the cause ends: each
/// creature's `PairedWith` is removed, and only a soulbond ability resolving again
/// (`r702_95a_soulbond`) pairs creatures.
pub fn r702_95e_paired_creature_becomes_unpaired(
    mut commands: Commands,
    paired: Query<(Entity, &cards::PairedWith)>,
    creatures: PairedCreature<'_, '_>,
) {
    let paired_creatures: Vec<(Entity, cards::PairedWith)> =
        paired.iter().map(|(entity, with)| (entity, *with)).collect();
    let creatures_to_unpair: BTreeSet<Entity> = paired_creatures
        .iter()
        .filter(|(creature, with)| !still_paired(*creature, *with, &creatures))
        .flat_map(|(creature, with)| [*creature, with.partner])
        .collect();
    for creature in creatures_to_unpair {
        bevy::log::trace!(
            target: "verdigris::702.95e",
            creature = ?creature,
            "a paired creature becomes unpaired"
        );
        commands.entity(creature).remove::<cards::PairedWith>();
    }
}

fn still_paired(
    creature: Entity,
    with: cards::PairedWith,
    creatures: &PairedCreature<'_, '_>,
) -> bool {
    still_creature(creature, with.partner, with.by, creatures)
        && still_creature(with.partner, creature, with.by, creatures)
}

fn still_creature(
    candidate: Entity,
    partner: Entity,
    player: players::PlayerId,
    creatures: &PairedCreature<'_, '_>,
) -> bool {
    creatures.get(candidate).is_ok_and(|(paired, controller)| {
        paired.is_some_and(|paired| paired.partner == partner && paired.by == player)
            && controller.is_some_and(|controller| **controller == player)
    })
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn when_the_partner_dies_the_bonus_is_gone_and_silverheart_can_pair_again() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WOLFIR_SILVERHEART, WATCHWOLF])
                .mana_pool(mana![3, G, G, G, W])
                .battlefield([GRIZZLY_BEARS]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [wolf_card] = game.player(p1).cards_in(HAND).exactly::<1>(WOLFIR_SILVERHEART)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([p1.cast(wolf_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOLFIR_SILVERHEART)?;
        assert_eq!(game.pt(wolf), Some(crate::pt!(8, 8)));
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert_eq!(game.pt(wolf), Some(crate::pt!(4, 4)));
        assert!(game.get::<cards::PairedWith>(wolf).is_none());
        let [watchwolf_card] = game.player(p1).cards_in(HAND).exactly::<1>(WATCHWOLF)?;
        game.play([p1.cast(watchwolf_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        let [watchwolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        assert_eq!(game.pt(wolf), Some(crate::pt!(8, 8)));
        assert_eq!(game.pt(watchwolf), Some(crate::pt!(7, 7)));
        Ok(())
    }

    #[test]
    fn a_control_change_ends_the_pair() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WOLFIR_SILVERHEART]).mana_pool(mana![3, G, G]).battlefield([GRIZZLY_BEARS]),
            P2.hand([ACT_OF_TREASON]).battlefield([MOUNTAIN, MOUNTAIN, MOUNTAIN]),
        ]);
        let [wolf_card] = game.player(p1).cards_in(HAND).exactly::<1>(WOLFIR_SILVERHEART)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [treason] = game.player(p2).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        game.play([p1.cast(wolf_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOLFIR_SILVERHEART)?;
        assert_eq!(game.pt(wolf), Some(crate::pt!(8, 8)));
        game.play([p1.end_turn()])?;
        for _ in 0..60 {
            let turn = *game.turn();
            if turn.step == turns::Step::PrecombatMain && turn.active == p2.id {
                break;
            }
            game.pass_priority_all()?;
        }
        let [mountain1, mountain2, mountain3] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<3>(MOUNTAIN)?;
        game.play([p2
            .activate_ability(mountain1.ability())
            .activate_ability(mountain2.ability())
            .activate_ability(mountain3.ability())])?;
        game.play([
            p2.cast(treason).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(wolf), Some(crate::pt!(4, 4)));
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
        Ok(())
    }
}
