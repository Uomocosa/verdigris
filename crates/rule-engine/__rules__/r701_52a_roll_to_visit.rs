use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, ResMut, With};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 701.52a To roll to visit your Attractions, roll a six-sided die. Then if you control one or
/// more Attractions with a number lit up that is equal to that result, each of those
/// Attractions has been “visited” and its visit ability triggers. See rule 717, “Attraction
/// Cards,” and rule 702.159, “Visit.”
///
/// # Notes
///
/// The roll is made by the announcing rule (`r717_4_roll_to_visit`, seeded `GameRng`) and
/// announced once per controlled Attraction so each visit ability reads its own
/// `THIS.provided(VISIT)`. This rule only records the roll (`Did`) and queues the visit
/// triggers: which numbers are lit is each ability's intervening-if (702.159a), checked by
/// the shared trigger machinery at 603.4 and again on resolution (608.2a).
pub fn r701_52a_roll_to_visit() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::RollToVisit>::resolved_by((record_the_roll, push_visit_triggers).chain())
}

fn record_the_roll(
    mut rolls: MessageReader<Resolve<events::RollToVisit>>,
    mut did_rolls: MessageWriter<Did<events::RollToVisit>>,
) {
    for event in rolls.read() {
        did_rolls.write(Did(**event));
    }
}

fn push_visit_triggers(
    mut given: MessageReader<Did<events::RollToVisit>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    let mut count = 0usize;
    for event in given.read() {
        count = count.saturating_add(1);
        queue.push_provided(&**event, sources.iter(), &answers);
    }
    bevy::log::trace!(target: "verdigris::603.2", event = "RollToVisit", count, "detector");
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::MAIN_1;
    use crate::events;
    use crate::testing::*;

    #[test]
    fn a_roll_matching_no_lit_number_visits_nothing() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().seed(3).players([P1.battlefield([INFORMATION_BOOTH]), P2]);
        let [_booth] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(INFORMATION_BOOTH)?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.pass_to(MAIN_1), p2.pass_to(MAIN_1)])?;
        game.pass_priority_all()?;
        assert!(
            game.did_rows::<events::RollToVisit>()
                .iter()
                .any(|row| { row.arg == "result" && row.value == frogmyr::Value::Int(4) }),
            "701.52a: Information Booth 218a lights 2 and 6, and seed 3 rolls a 4 first"
        );
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            1,
            "702.159a: no lit number matches, so the visit ability does not trigger; the one card in hand is the turn's drawn card"
        );
        Ok(())
    }
}
