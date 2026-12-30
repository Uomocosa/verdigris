use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, ResMut, With};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::counters;
use crate::events;
use crate::rules;
use crate::stack;

/// 122.3. If a permanent has both a +1/+1 counter and a -1/-1 counter on it, N +1/+1 and N -1/-1
/// counters are removed from it as a state-based action, where N is the smaller of the number of
/// +1/+1 and -1/-1 counters on it. See rule 704.
///
/// # See also
///
/// 122.1. A counter is a marker placed on an object or player that modifies its characteristics
/// and/or interacts with a rule, ability, or effect. Counters are not objects and have no
/// characteristics. Notably, a counter is not a token, and a token is not a counter. Counters with
/// the same name or description are interchangeable.
///
/// 603.2. Whenever a game event or game state matches a triggered ability’s trigger event, that
/// ability automatically triggers. The ability doesn’t do anything at this point.
///
/// 702.63a Vanishing is a keyword that represents three abilities. “Vanishing N” means “This
/// permanent enters with N time counters on it,” “At the beginning of your upkeep, if this
/// permanent has a time counter on it, remove a time counter from it,” and “When the last time
/// counter is removed from this permanent, sacrifice it.”
///
/// # Notes
///
/// The event keeps its `122.3/remove-counters` id from the cancellation rule, although 122.3 is
/// only one case of removal: 122.1 is the general counter rule, and the event also carries
/// removals from card effects. The last-time-counter trigger reads this `Did` and compares the
/// removed `kind` (702.63a). Only a removal that actually took counters writes `Did`: 122.1 says
/// counters are markers, so a saturating removal of nothing did not remove a counter and cannot
/// make “the last time counter was removed” true.
pub fn r122_3_remove_counters() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::RemoveCounters>::resolved_by(
        (remove_counters, push_counter_removal_triggers).chain(),
    )
}

fn remove_counters(
    mut removals: MessageReader<Resolve<events::RemoveCounters>>,
    mut removed: MessageWriter<Did<events::RemoveCounters>>,
    mut counted: Query<&mut counters::Counters>,
) {
    for removal in removals.read() {
        let actually_removed = counted.get_mut(removal.recipient).map_or(0, |mut held| {
            let available = held.get(removal.kind);
            let removed = removal.amount.min(available);
            held.remove(removal.kind, removal.amount);
            removed
        });
        bevy::log::trace!(
            target: "verdigris::122.3",
            recipient = ?removal.recipient,
            kind = ?removal.kind,
            requested = removal.amount,
            removed = actually_removed,
            "remove counters"
        );
        if actually_removed == 0 {
            continue;
        }
        removed.write(Did(events::RemoveCounters {
            amount: actually_removed,
            ..**removal
        }));
    }
}

fn push_counter_removal_triggers(
    mut removed: MessageReader<Did<events::RemoveCounters>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    let mut count = 0usize;
    for event in removed.read() {
        count = count.saturating_add(1);
        queue.push_provided(&**event, sources.iter(), &answers);
    }
    bevy::log::trace!(target: "verdigris::603.2", event = "RemoveCounters", count, "detector");
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;
    use magic_vocabulary::TIME;
    use magic_vocabulary::logic::event::Event;

    use crate::PLUS_ONE_PLUS_ONE;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    #[test]
    fn counter_kind_condition_reads_the_removed_kind() {
        let (mut game, _) = MockGame::new([P1, P2]);
        let time = events::RemoveCounters {
            recipient: Entity::PLACEHOLDER,
            kind: TIME,
            amount: 1,
            cause: events::RemoveCounters::ID,
        };
        let plus_one = events::RemoveCounters {
            kind: PLUS_ONE_PLUS_ONE,
            ..time
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let is_time = events::RemoveCounters::KIND.is_counter(TIME);
                assert!(answers.eval(&is_time, &time, None));
                assert!(!answers.eval(&is_time, &plus_one, None));
            })
            .unwrap();
    }
}
