use std::collections::{BTreeMap, BTreeSet};

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, Query, ResMut};

use crate::Did;
use crate::cards;
use crate::events;
use crate::rules;
use crate::turns;

/// 702.22h If an attacking creature becomes blocked by a creature, each other creature in the
/// same band as the attacking creature becomes blocked by that same blocking creature.
///
/// 702.22i If one member of a band would become blocked due to an effect, the entire band
/// becomes blocked.
///
/// # Notes
///
/// 702.22g “Banding doesn’t cause attacking creatures to share abilities, nor does it remove
/// any abilities. The attacking creatures in a band are separate permanents.” holds as
/// written: propagation touches only `Blocked` / `BlockedBy` / the blocker's `Blocking`.
///
/// 702.22i rides on 702.22h here: this system reads every `BecomeBlocked`, declared or by an
/// effect, and spreads it to the band; a bandmate that was already blocked gains the blocker
/// in its `BlockedBy` without a second `BecomeBlocked` (509.3c: only an unblocked creature
/// becomes blocked). 702.22e (the band lasts even if banding is later removed) and 702.22f
/// (removed from combat, removed from the band) are performed with the other combat removals
/// in `r506_4` and `r511_3`, which also drop `Band`.
pub fn r702_22h_r702_22i_banding() -> ScheduleConfigs<ScheduleSystem> {
    (propagate_band_blocks, announce_band_blocks).chain()
}

const CAUSE: rules::EventId = rules::EventId("702.22h/banded-blocked");

fn propagate_band_blocks(
    mut became_blocked: MessageReader<Did<events::BecomeBlocked>>,
    mut commands: Commands,
    bands: Query<&cards::Band>,
    blocked_by: Query<&cards::BlockedBy>,
    blocking: Query<&cards::Blocking>,
    was_blocked: Query<Has<cards::Blocked>>,
    mut to_announce: ResMut<turns::BandBlocksToAnnounce>,
) {
    let mut blocked_by_additions: BTreeMap<Entity, BTreeSet<Entity>> = BTreeMap::new();
    let mut blocking_additions: BTreeMap<Entity, BTreeSet<Entity>> = BTreeMap::new();
    let mut newly_blocked: Vec<Entity> = Vec::new();
    for blocked in became_blocked.read() {
        let Ok(band) = bands.get(blocked.creature) else {
            continue;
        };
        let blockers: Vec<Entity> = blocked_by
            .get(blocked.creature)
            .map_or_else(|_| Vec::new(), cards::BlockedBy::blockers);
        if blockers.is_empty() {
            continue;
        }
        bevy::log::trace!(target: "verdigris::702.22h", creature = ?blocked.creature, blockers = ?blockers, band = ?band.members(), "propagating blocked to the band");
        for member in band.others(blocked.creature) {
            for blocker in &blockers {
                blocked_by_additions.entry(member).or_default().insert(*blocker);
                blocking_additions.entry(*blocker).or_default().insert(member);
            }
            if !was_blocked.get(member).unwrap_or(false) && !newly_blocked.contains(&member) {
                newly_blocked.push(member);
            }
        }
    }
    for (member, additions) in blocked_by_additions {
        let mut blockers: BTreeSet<Entity> = blocked_by.get(member).map_or_else(
            |_| BTreeSet::new(),
            |existing| existing.blockers().into_iter().collect(),
        );
        blockers.extend(additions);
        if let Some(relation) = cards::BlockedBy::from_blockers(blockers) {
            commands.entity(member).insert((cards::Blocked, relation));
        }
    }
    to_announce.extend(newly_blocked);
    for (blocker, additions) in blocking_additions {
        let mut attackers: BTreeSet<Entity> = blocking.get(blocker).map_or_else(
            |_| BTreeSet::new(),
            |existing| existing.attackers().into_iter().collect(),
        );
        attackers.extend(additions);
        if let Some(relation) = cards::Blocking::from_attackers(attackers) {
            commands.entity(blocker).insert(relation);
        }
    }
}

fn announce_band_blocks(
    mut writes: MessageWriter<Did<events::BecomeBlocked>>,
    mut to_announce: ResMut<turns::BandBlocksToAnnounce>,
) {
    for creature in std::mem::take(&mut **to_announce) {
        writes.write(Did(events::BecomeBlocked {
            creature,
            cause: CAUSE,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn blocking_one_member_of_a_band_blocks_the_whole_band() -> TestResult {
        const BENALISH_HERO: Card = Card::from_reference(magic_vocabulary::testing::BENALISH_HERO);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BENALISH_HERO, BENALISH_HERO, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [hero_1, hero_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BENALISH_HERO)?;
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers_in_bands([[hero_1, hero_2, bears_1]]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(bears_2, hero_2)])])?;

        for member in [hero_1, hero_2, bears_1] {
            assert!(
                game.has::<cards::Blocked>(member),
                "702.22h: every creature in the band is blocked"
            );
            assert_eq!(
                game.get::<cards::BlockedBy>(member),
                Some(cards::BlockedBy::One(bears_2.into())),
                "702.22h: each band member is blocked by the same blocking creature"
            );
        }
        assert_eq!(
            game.get::<cards::Blocking>(bears_2),
            Some(cards::Blocking::Many(
                [hero_1, hero_2, bears_1].into_iter().map(Into::into).collect()
            )),
            "702.22h: the blocker blocks every creature in the band"
        );
        Ok(())
    }
}
