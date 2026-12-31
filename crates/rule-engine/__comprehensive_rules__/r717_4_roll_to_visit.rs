use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageWriter, Query, ResMut, With};

use crate::ATTRACTION;
use crate::Attempt;
use crate::GameToBeDeleted;
use crate::cards;
use crate::events;
use crate::rules;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;

/// 717.4. As a player’s precombat main phase begins, a player who controls one or more
/// Attractions rolls to visit their Attractions. See rules 703.4g and 701.52, “Roll to Visit
/// Your Attractions.” This turn-based action doesn’t use the stack.
///
/// # See also
///
/// 703.4g Immediately after the action of placing lore counters has been completed, if the
/// active player controls any Attractions, that player rolls to visit their Attractions. See
/// rule 701.52, “Roll to Visit Your Attractions.”
///
/// 701.52a To roll to visit your Attractions, roll a six-sided die. Then if you control one
/// or more Attractions with a number lit up that is equal to that result, each of those
/// Attractions has been “visited” and its visit ability triggers. See rule 717, “Attraction
/// Cards,” and rule 702.159, “Visit.”
///
/// # Notes
///
/// Registered immediately after `r714_3b_put_lore_counter` (703.4g's “immediately after the
/// action of placing lore counters”), in the same step-started pass; the lore puts and this
/// roll both settle before priority, so no player acts between them. The die is the seeded
/// `GameRng` (701.52a imposes no choice), rolled once here and announced once per controlled
/// Attraction (`r701_52a_roll_to_visit`).
pub fn r717_4_roll_to_visit() -> ScheduleConfigs<ScheduleSystem> {
    roll_to_visit.run_if(turns::Step::PrecombatMain.begins())
}

fn roll_to_visit(
    mut rolls: MessageWriter<Attempt<events::RollToVisit>>,
    mut rng: ResMut<rules::GameRng>,
    game: GameToBeDeleted,
    attractions: Query<(Entity, &cards::Controller), With<cards::OnBattlefield>>,
    answers: rules::Rules,
) {
    let Some(active_player) = game.active_player() else {
        return;
    };
    let mut controlled: Vec<Entity> = Vec::new();
    for (attraction, controller) in &attractions {
        if **controller == active_player.id
            && answers.characteristics(attraction, false).subtypes.contains(ATTRACTION)
        {
            controlled.push(attraction);
        }
    }
    if controlled.is_empty() {
        return;
    }
    let result = u32::try_from(rng.next_below(6).saturating_add(1)).unwrap_or(1);
    bevy::log::trace!(
        target: "verdigris::701.52a",
        player = ?active_player.id,
        result,
        attractions = ?controlled,
        "roll to visit: one six-sided die, announced to each controlled attraction"
    );
    for attraction in controlled {
        rolls.write(Attempt(events::RollToVisit {
            attraction,
            player: active_player.id,
            result,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::MAIN_1;
    use crate::events;
    use crate::testing::*;

    #[test]
    fn at_the_precombat_main_beginning_a_lit_roll_triggers_the_visit_ability() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([INFORMATION_BOOTH]), P2]);
        let [_booth] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(INFORMATION_BOOTH)?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.pass_to(MAIN_1), p2.pass_to(MAIN_1)])?;
        game.pass_priority_all()?;
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            2,
            "702.159a/717.5: Information Booth 218a lights 2 and 6 and the default seed 0 rolls a 2 first, so besides the turn's drawn card the visit ability triggers and draws another"
        );
        game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
        assert_eq!(game.stack().count(), 0, "the visit ability has resolved");

        let (mut game, [p1, p2]) =
            MockGame::builder().seed(1).players([P1.battlefield([INFORMATION_BOOTH]), P2]);
        let [_booth] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(INFORMATION_BOOTH)?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.pass_to(MAIN_1), p2.pass_to(MAIN_1)])?;
        game.pass_priority_all()?;
        assert!(
            game.did_rows::<events::RollToVisit>()
                .iter()
                .any(|row| row.arg == "result" && row.value == frogmyr::Value::Int(6)),
            "702.159a: seed 1 rolls a 6"
        );
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            2,
            "702.159a: a roll of 6 visits, as 6 is also lit up on Information Booth 218a"
        );
        Ok(())
    }
}
