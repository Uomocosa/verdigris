use bevy::ecs::change_detection::DetectChanges;
use bevy::prelude::{Changed, Entity, MessageWriter, Query, Ref, With};

use crate::Did;
use crate::cards;
use crate::effects;
use crate::events;

type ChangedController<'w, 's> = Query<
    'w,
    's,
    (Entity, Ref<'static, cards::Controller>),
    (With<cards::OnBattlefield>, Changed<cards::Controller>),
>;

/// 613.1b Layer 2: Control-changing effects are applied.
///
/// # See also
///
/// 613.5. The application of continuous effects as described by the layer system is continually and
/// automatically performed by the game. All resulting changes to an object’s characteristics are
/// instantaneous.
///
/// 110.2. A permanent’s owner is the same as the owner of the card that represents it (unless it’s
/// a token; see rule 111.2). A permanent’s controller is, by default, the player under whose
/// control it entered the battlefield. Every permanent has a controller.
///
/// 603.10d Abilities that trigger when a player loses control of an object or when a player’s
/// opponent gains control of an object from that player look back in time.
///
/// 506.4. A permanent is removed from combat if it leaves the battlefield, if its controller
/// changes, if it phases out, if an effect specifically removes it from combat, if it’s a
/// planeswalker that’s being attacked and stops being a planeswalker, if it’s a battle that’s being
/// attacked and stops being a battle, or if it’s an attacking or blocking creature that regenerates
/// (see rule 701.19), stops being a creature, or becomes a battle. A creature that’s removed from
/// combat stops being an attacking, blocking, blocked, and/or unblocked creature. A planeswalker or
/// battle that’s removed from combat stops being attacked.
///
/// 302.6. A creature’s activated ability with the tap symbol or the untap symbol in its activation
/// cost can’t be activated unless the creature has been under its controller’s control continuously
/// since their most recent turn began. A creature can’t attack unless it has been under its
/// controller’s control continuously since their most recent turn began. This rule is informally
/// called the “summoning sickness” rule.
///
/// 514.2. Second, the following actions happen simultaneously: all damage marked on permanents
/// (including phased-out permanents) is removed and all “until end of turn” and “this turn” effects
/// end. This turn-based action doesn’t use the stack.
///
/// 701.26b To untap a permanent, rotate it back to the upright position from a sideways position.
/// Only tapped permanents can be untapped.
///
/// # Notes
///
/// The layer pass writes `cards::Controller` from `cards::EnteredUnder` (110.2) plus layer-2
/// effects. This system turns each real change into `Did<events::GainControl>` (603.10d look
/// back), for both directions: a control-changing effect starting and one ending at 514.2. A
/// permanent that just entered has its controller added, not changed: 110.2 makes that the
/// default, not a gain, so `Ref::is_added` skips it. Two changes to one object in one tick
/// collapse into the last one.
pub fn r613_1b_control_changing_effects(
    mut gained: MessageWriter<Did<events::GainControl>>,
    changed: ChangedController<'_, '_>,
    effects: Query<&effects::ContinuousEffect>,
) {
    for (permanent, controller) in &changed {
        if controller.is_added() {
            continue;
        }
        let duration = effects
            .iter()
            .filter(|effect| {
                effect.affected == permanent
                    && matches!(
                        &effect.modification,
                        effects::Modification::Characteristic(effects::Layered::GainControl(_))
                    )
            })
            .max_by_key(|effect| effect.timestamp)
            .map_or(effects::Duration::Instant, |effect| effect.until);
        gained.write(Did(events::GainControl {
            object: permanent,
            player: **controller,
            duration,
        }));
        bevy::log::trace!(
            target: "verdigris::613.1b",
            ?permanent,
            player = ?**controller,
            ?duration,
            "control change"
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND};

    #[test]
    fn control_change_is_announced() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ACT_OF_TREASON]).mana_pool(mana![2, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(treason).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();

        let for_p1 = game
            .did_rows::<events::GainControl>()
            .iter()
            .filter(|row| {
                row.arg == *events::GainControl::PLAYER
                    && row.value == frogmyr::Value::Entity((*p1.id).to_bits())
            })
            .count();
        assert_eq!(for_p1, 1, "one GainControl for the player who took control");

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.tick();
        game.tick();

        let for_p2 = game
            .did_rows::<events::GainControl>()
            .iter()
            .filter(|row| {
                row.arg == *events::GainControl::PLAYER
                    && row.value == frogmyr::Value::Entity((*p2.id).to_bits())
            })
            .count();
        assert_eq!(for_p2, 1, "one GainControl when control returns at cleanup");
        Ok(())
    }
}
