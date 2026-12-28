use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::Entity;
use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, With};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::zones;

/// 702.112b
///
/// Renowned is a designation that has no rules meaning other than to act as a marker that
/// the renown ability and other spells and abilities can identify. Only permanents can be or become
/// renowned. Once a permanent becomes renowned, it stays renowned until it leaves the battlefield.
/// Renowned is neither an ability nor part of the permanent’s copiable values.
pub fn r702_112b_becomes_designation() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::BecomeDesignation>::resolved_by(becomes_designation).chain()
}

fn becomes_designation(
    mut becoming: MessageReader<Resolve<events::BecomeDesignation>>,
    mut did: MessageWriter<Did<events::BecomeDesignation>>,
    mut commands: Commands,
    mut designated: Query<&mut cards::Designations>,
    left: Query<(), With<zones::LeftZone>>,
) {
    let mut fresh: std::collections::BTreeMap<Entity, cards::Designations> =
        std::collections::BTreeMap::new();
    for event in becoming.read() {
        if left.get(event.object).is_ok() {
            bevy::log::debug!(
                target: "verdigris::702.112b",
                object = ?event.object,
                designation = ?event.designation,
                "object left the battlefield, so it is not a permanent and cannot become designated"
            );
            continue;
        }
        if let Ok(mut held) = designated.get_mut(event.object) {
            held.insert(event.designation);
        } else {
            fresh.entry(event.object).or_default().insert(event.designation);
        }
        did.write(Did(**event));
    }
    for (object, held) in fresh {
        commands.entity(object).insert(held);
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::RENOWNED;
    use crate::cards;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn renown_gives_the_attacker_the_renowned_designation() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TOPAN_FREEBLADE]), P2]);
        let [freeblade] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TOPAN_FREEBLADE)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([freeblade]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.get::<cards::Designations>(freeblade).is_some_and(|held| held.contains(RENOWNED))
        );
        Ok(())
    }
}
