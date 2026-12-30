use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{MessageWriter, Query, Res};

use crate::Attempt;
use crate::events;
use crate::history;
use crate::rules;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;
use magic_vocabulary::logic::event::Event;

const CAUSE: rules::EventId = rules::EventId("502.2/day-night-check");

/// 502.2. Second, if it’s day and the previous turn’s active player didn’t cast any spells
/// during that turn, it becomes night. If it’s night and the previous turn’s active player cast
/// two or more spells during that turn, it becomes day. If it’s neither day nor night, this
/// check doesn’t happen and it remains neither. This turn-based action doesn’t use the stack.
/// See rule 730, “Day and Night.”
///
/// # Notes
///
/// “The previous turn” is the turn numbered one less than the current turn, also after an
/// extra turn (500.7): turn numbers only ever increase by one, and the active player of that
/// turn is read from `GameHistory::step_starts`. Only `Did<Cast>` rows count, so a copy that
/// wasn’t cast (707.10: “a copy of a spell isn’t cast”) never counts. The history is read only
/// here, at the untap step, never in every update. Not modelled: 730.2a’s “Multiplayer games
/// using the shared team turns option (see rule 805) use a modified rule: if it’s day and no
/// player from the previous turn’s active team cast a spell during that turn, it becomes
/// night”, 730.2b’s shared-team version, and 502.2a — shared team turns (805) aren’t modelled.
pub fn r502_2_day_night() -> ScheduleConfigs<ScheduleSystem> {
    day_night_check.run_if(turns::Step::Untap.begins())
}

fn day_night_check(
    mut becomes_day: MessageWriter<Attempt<events::BecomesDay>>,
    mut becomes_night: MessageWriter<Attempt<events::BecomesNight>>,
    day_night: Res<turns::DayNight>,
    state: Res<turns::TurnState>,
    histories: Query<&history::GameHistory>,
) {
    let day_night = day_night.into_inner();
    let state = state.into_inner();
    if *day_night == turns::DayNight::Neither {
        return;
    }
    let Ok(history) = histories.single() else {
        return;
    };
    let Some(previous_turn) = state.turn.number.checked_sub(1) else {
        return;
    };
    let Some(previous_active_player) = history
        .step_starts
        .iter()
        .rev()
        .find(|started| started.turn == previous_turn)
        .map(|started| started.active)
    else {
        return;
    };
    let spells_cast = history
        .happened_rows
        .iter()
        .filter(|row| {
            row.turn == previous_turn
                && row.event == *events::Cast::ID
                && row.arg == *events::Cast::CASTER
                && row.value == frogmyr::Value::Entity(previous_active_player.to_bits())
        })
        .count();
    bevy::log::trace!(
        target: "verdigris::502.2",
        designation = ?*day_night,
        previous_turn,
        previous_active_player = ?previous_active_player,
        spells_cast,
        "day/night check at the untap step"
    );
    match *day_night {
        turns::DayNight::Day if spells_cast == 0 => {
            becomes_night.write(Attempt(events::BecomesNight { cause: CAUSE }));
        }
        turns::DayNight::Night if spells_cast >= 2 => {
            becomes_day.write(Attempt(events::BecomesDay { cause: CAUSE }));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::pt;
    use crate::testing::*;
    use crate::turns;
    use magic_vocabulary::terms;

    #[test]
    fn daybound_makes_it_day_then_no_spells_make_night_and_two_spells_make_day() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TAVERN_RUFFIAN]),
            P2.hand([ORNITHOPTER, ORNITHOPTER]),
        ]);
        let [tavern] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAVERN_RUFFIAN)?;
        game.pass_priority()?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Day,
            "702.145d: a permanent with daybound makes it day"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Night,
            "502.2: the previous turn’s active player cast no spells"
        );
        game.pass_priority()?;
        assert_eq!(
            game.get::<cards::CardDefinition>(tavern).unwrap().up(),
            terms::Face::Back,
            "702.145c: it’s night, so the front-face-up daybound permanent transforms"
        );
        assert_eq!(
            *game.get::<cards::CardDefinition>(tavern).unwrap().name,
            "Tavern Smasher"
        );
        assert_eq!(game.pt(tavern), Some(pt!(6, 5)), "Tavern Smasher is 6/5");
        let [ornithopter_1, ornithopter_2] =
            game.player(p2).cards_in(HAND).exactly::<2>(ORNITHOPTER)?;
        game.play([
            p1.pass_to(turns::Step::PrecombatMain),
            p2.pass_to(turns::Step::PrecombatMain),
            p2.cast(ornithopter_1).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p2.cast(ornithopter_2).pass_priority(), p1.pass_priority()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Day,
            "502.2: the previous turn’s active player cast two spells"
        );
        game.pass_priority()?;
        assert_eq!(
            game.get::<cards::CardDefinition>(tavern).unwrap().up(),
            terms::Face::Front,
            "702.145f: it’s day, so the back-face-up nightbound permanent transforms"
        );
        assert_eq!(
            *game.get::<cards::CardDefinition>(tavern).unwrap().name,
            "Tavern Ruffian"
        );
        assert_eq!(game.pt(tavern), Some(pt!(2, 5)), "Tavern Ruffian is 2/5");
        Ok(())
    }

    #[test]
    fn one_spell_cast_by_the_previous_active_player_keeps_night() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TAVERN_RUFFIAN]), P2.hand([ORNITHOPTER])]);
        game.pass_priority()?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert_eq!(game.day_night(), turns::DayNight::Night);
        let [ornithopter] = game.player(p2).cards_in(HAND).exactly::<1>(ORNITHOPTER)?;
        game.play([
            p1.pass_to(turns::Step::PrecombatMain),
            p2.pass_to(turns::Step::PrecombatMain),
            p2.cast(ornithopter).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Night,
            "502.2: one spell is neither zero nor two or more"
        );
        Ok(())
    }

    #[test]
    fn the_check_reads_the_previous_turns_active_player_in_a_three_player_game() -> TestResult {
        fn drive_to(
            game: &mut MockGame,
            players: [TestPlayer; 3],
            active: TestPlayer,
            step: turns::Step,
        ) -> TestResult {
            use crate::CHOOSE_DEFENDING_PLAYER;
            use crate::actions::Choice;

            let [p1, p2, p3] = players;
            let mut guard: u32 = 0;
            while !(*game.turn().active == *active.id && game.turn().step == step) {
                match game.pending_choice() {
                    Some(Choice::Pick(choice)) if choice.id == CHOOSE_DEFENDING_PLAYER => {
                        if *choice.player == *p1.id {
                            game.play([p1.choose_defending_player(p2)])?;
                        } else if *choice.player == *p2.id {
                            game.play([p2.choose_defending_player(p3)])?;
                        } else {
                            game.play([p3.choose_defending_player(p1)])?;
                        }
                    }
                    _ => game.pass_priority()?,
                }
                guard = guard.saturating_add(1);
                assert!(guard < 500, "drive budget");
            }
            game.tick();
            Ok(())
        }

        let (mut game, [p1, p2, p3]) = MockGame::new([
            P1.battlefield([TAVERN_RUFFIAN]),
            P2.hand([ORNITHOPTER, ORNITHOPTER]),
            P3,
        ]);
        game.pass_priority()?;
        assert_eq!(game.day_night(), turns::DayNight::Day);
        drive_to(&mut game, [p1, p2, p3], p2, turns::Step::Upkeep)?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Night,
            "502.2: P1’s turn had no spells cast by its active player"
        );
        drive_to(&mut game, [p1, p2, p3], p2, turns::Step::PrecombatMain)?;
        let [ornithopter_1, ornithopter_2] =
            game.player(p2).cards_in(HAND).exactly::<2>(ORNITHOPTER)?;
        game.play([
            p2.cast(ornithopter_1).pass_priority(),
            p3.pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([
            p2.cast(ornithopter_2).pass_priority(),
            p3.pass_priority(),
            p1.pass_priority(),
        ])?;
        drive_to(&mut game, [p1, p2, p3], p3, turns::Step::Upkeep)?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Day,
            "502.2: the turn before P3’s was P2’s, and P2 cast two spells"
        );
        drive_to(&mut game, [p1, p2, p3], p1, turns::Step::Upkeep)?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Night,
            "502.2: the turn before P1’s was P3’s, and P3 cast no spells"
        );
        Ok(())
    }
}
