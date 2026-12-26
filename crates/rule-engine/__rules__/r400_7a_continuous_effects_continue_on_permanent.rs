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
/// The set retargeted is every continuous effect whose affected object is the spell or an object
/// the spell was before the cast moved it (its `LeftZone` chain: the exiled card a suspend cast
/// starts from). A grant performed by the casting effect names that earlier object (`THIS` is
/// the ability's source), and 400.7h lets the other parts of that effect find the new object:
/// “If an effect allows a nonland card to be cast, other parts of that effect can find the new
/// object that card becomes after it moves to the stack as a result of being cast this way.”
/// Chasing the chain at the stack-to-battlefield move covers both shapes in one place.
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
    let mut current = affected;
    for _ in 0..16 {
        if current == spell {
            return true;
        }
        let Ok(left) = left_zones.get(current) else {
            return false;
        };
        current = **left;
    }
    false
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn a_continuous_effect_on_a_spell_continues_on_the_permanent_it_becomes() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([DURKWOOD_BALOTH]).mana_pool(mana![G]), P2]);
        let [baloth] = game.player(p1).cards_in(HAND).exactly::<1>(DURKWOOD_BALOTH)?;
        game.play([p1.suspend(baloth)])?;

        for _ in 0..5 {
            game.play([p1.end_turn(), p2.end_turn()])?;
            game.play([p2.end_turn(), p1.end_turn()])?;
            game.play([p1.pass_to(turns::Step::Upkeep)])?;
            game.play([p1.pass_priority(), p2.pass_priority()])?;
        }
        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority()?;
        }
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DURKWOOD_BALOTH)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;
        game.play([p1.declare_attackers([on_battlefield])])?;
        assert!(
            game.is_attacking(on_battlefield),
            "400.7a: the haste granted to the spell applies to the permanent it becomes"
        );
        Ok(())
    }
}
