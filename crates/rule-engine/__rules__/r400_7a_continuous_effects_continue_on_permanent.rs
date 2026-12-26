use bevy::prelude::{Entity, MessageReader, Query};

use crate::BATTLEFIELD;
use crate::Did;
use crate::STACK;
use crate::effects;
use crate::events;
use crate::zones;

/// 400.7a Effects from spells, activated abilities, and triggered abilities that change the
/// characteristics or controller of a permanent spell on the stack continue to apply to the
/// permanent that spell becomes.
///
/// # See also
///
/// 400.7. An object that moves from one zone to another becomes a new object with no memory of, or
/// relation to, its previous existence. This rule has the following exceptions.
///
/// # Notes
///
/// The set retargeted is every continuous effect whose affected object is the spell or one
/// `LeftZone` step before it (the exiled card a suspend cast starts from, whose `LeftZone` is
/// the spell). A grant performed by the casting effect names that earlier object (`THIS` is
/// the ability's source), and 400.7h lets the other parts of that effect find the new object:
/// “If an effect allows a nonland card to be cast, other parts of that effect can find the new
/// object that card becomes after it moves to the stack as a result of being cast this way.”
/// One step only: a former permanent is two steps away (hand, then stack), and 400.7 gives the
/// recast card “no memory of, or relation to, its previous existence”, so an effect on the old
/// permanent does not continue on the new one.
/// A mutating spell does not move to the battlefield here (it merges, 608.3d), so an effect on
/// it is not retargeted; no card in the pool grants one to a mutating spell.
pub fn r400_7a_continuous_effects_continue_on_permanent(
    mut moves: MessageReader<Did<events::MoveToZone>>,
    mut applied: Query<&mut effects::ContinuousEffect>,
    left_zones: Query<&zones::LeftZone>,
    zones: zones::ZoneLookup,
) {
    for moved in moves.read() {
        let Some(from) = moved.from else {
            continue;
        };
        if !zones.contains(STACK, from) || !zones.contains(BATTLEFIELD, moved.to) {
            continue;
        }
        let Ok(left) = left_zones.get(moved.object) else {
            continue;
        };
        let permanent = **left;
        if permanent == moved.object {
            continue;
        }
        for mut effect in applied
            .iter_mut()
            .filter(|effect| continues_on(effect.affected, moved.object, &left_zones))
        {
            bevy::log::trace!(
                target: "verdigris::400.7a",
                spell = ?moved.object,
                permanent = ?permanent,
                "400.7a: continuous effect continues on the permanent the spell becomes"
            );
            effect.affected = permanent;
        }
    }
}

fn continues_on(affected: Entity, spell: Entity, left_zones: &Query<&zones::LeftZone>) -> bool {
    affected == spell || left_zones.get(affected).is_ok_and(|left| **left == spell)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn a_recast_creature_does_not_keep_giant_growth() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GIANT_GROWTH, UNSUMMON])
                .battlefield([GRIZZLY_BEARS])
                .mana_pool(mana![G, U, 1, G]),
            P2,
        ]);
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(growth).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.pt(bears), Some(crate::pt!(5, 5)));
        game.play([
            p1.cast(unsummon).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(in_hand).pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        let [again] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.pt(again),
            Some(crate::pt!(2, 2)),
            "400.7: a new object"
        );
        Ok(())
    }
}
