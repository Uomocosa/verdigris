use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, MessageReader, MessageWriter, Query};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::rules;
use crate::rust;

/// 701.3. Attach
///
/// # See also
///
/// 701.3a To attach an Aura, Equipment, or Fortification to an object or player means to take it
/// from where it currently is and put it onto that object or player. If something is attached to a
/// permanent on the battlefield, it’s customary to place it so that it’s physically touching the
/// permanent. An Aura, Equipment, or Fortification can’t be attached to an object or player it
/// couldn’t enchant, equip, or fortify, respectively.
///
/// 701.3b If an effect tries to attach an Aura, Equipment, or Fortification to an object or player
/// it can’t be attached to, the Aura, Equipment, or Fortification doesn’t move. If an effect tries
/// to attach an Aura, Equipment, or Fortification to the object or player it’s already attached to,
/// the effect does nothing. If an effect tries to attach an object that isn’t an Aura, Equipment,
/// or Fortification to another object or player, the effect does nothing and the first object
/// doesn’t move.
///
/// 701.3c Attaching an Aura, Equipment, or Fortification on the battlefield to a different object
/// or player causes the Aura, Equipment, or Fortification to receive a new timestamp.
///
/// # See also (continued)
///
/// 701.3d To “unattach” an Equipment from a creature means to move it away from that creature so
/// the Equipment is on the battlefield but is not equipping anything. It should no longer be
/// physically touching any creature. If an Aura, Equipment, or Fortification that was attached to
/// an object or player ceases to be attached to it, that counts as “becoming unattached [from that
/// object or player]”; this includes if that Aura, Equipment, or Fortification leaves the
/// battlefield, the object leaves the zone it was in, or that player leaves the game.
///
/// # Notes
///
/// 701.3a forbids an attachment the object couldn't enchant, equip or fortify; the engine asks
/// `rust::Evaluator::legal` on the `Attach` event, which reads the protection restrictions on the
/// target and the enchant restriction on the Aura itself (702.5a: “can’t be attached to” anything
/// but its quality). The new timestamp is not modelled because timestamps are not tracked for
/// attachments today. Becoming unattached without a `Detach` event (for example the host leaving
/// the battlefield, 704.5n) removes `Enchanting` there; the `Detach` event above is the deliberate
/// unattach an effect performs, and both end a reconfigure effect (702.151b).
pub fn r701_3_attach() -> ScheduleConfigs<ScheduleSystem> {
    (
        Attempt::<events::Attach>::resolved_by(attach_to_target),
        Attempt::<events::Detach>::resolved_by(detach_from_target),
    )
        .chain()
}

fn attach_to_target(
    mut attaches: MessageReader<Resolve<events::Attach>>,
    mut did_attaches: MessageWriter<Did<events::Attach>>,
    mut commands: Commands,
    enchanting: Query<&cards::Enchanting>,
    answers: rules::Rules,
) {
    for attach in attaches.read() {
        if enchanting.get(attach.object).is_ok_and(|held| **held == attach.target) {
            continue;
        }
        if !rust::Evaluator::legal(&answers, &**attach) {
            bevy::log::debug!(target: "verdigris::701.3a", ?attach, "attachment refused");
            continue;
        }
        commands.entity(attach.object).insert(cards::Enchanting(attach.target));
        did_attaches.write(Did(**attach));
    }
}

fn detach_from_target(
    mut detaches: MessageReader<Resolve<events::Detach>>,
    mut did_detaches: MessageWriter<Did<events::Detach>>,
    mut commands: Commands,
    enchanting: Query<&cards::Enchanting>,
) {
    for detach in detaches.read() {
        if enchanting.get(detach.object).is_ok_and(|held| **held == detach.target) {
            commands.entity(detach.object).remove::<cards::Enchanting>();
            did_detaches.write(Did(**detach));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn equipping_attaches_the_equipment_and_gives_the_creature_its_bonus() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BONESPLITTER, GRIZZLY_BEARS]).mana_pool(mana![1]),
            P2,
        ]);
        let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(bonesplitter.activated_ability()).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.last_rejection().is_none());
        assert!(game.card(bonesplitter).is_in(BATTLEFIELD).of(p1));
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        assert_eq!(
            game.get::<cards::Enchanting>(bonesplitter),
            Some(cards::Enchanting(*bears))
        );
        assert_eq!(game.pt(bears), Some(crate::pt!(4, 2)));
        Ok(())
    }
}
