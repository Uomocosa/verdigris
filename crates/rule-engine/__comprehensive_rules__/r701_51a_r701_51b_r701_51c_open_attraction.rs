use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, MessageReader, MessageWriter};

use crate::Attempt;
use crate::BATTLEFIELD;
use crate::COMMAND_ZONE;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::rules;
use crate::zones;
use magic_vocabulary::logic::event::Event;

/// 701.51b To open an Attraction, move the top card of your Attraction deck off the Attraction
/// deck, turn it face up, and put it onto the battlefield under your control.
///
/// 701.51a A player may open an Attraction only during a game in which that player is playing
/// with an Attraction deck (see rule 717, “Attraction Cards”).
///
/// 701.51c An ability which triggers whenever a player opens an Attraction triggers when that
/// player puts an Attraction card onto the battlefield while performing the instruction in
/// the above rule. If an effect prevents that Attraction from entering the battlefield or
/// replaces entering the battlefield with another event, that ability doesn’t trigger.
///
/// # See also
///
/// 717.3. Effects can cause an Attraction card to enter the battlefield from the command zone.
/// See rule 701.51, “Open an Attraction.”
///
/// # Notes
///
/// The Attraction deck is the player's pile in the command zone (717.2); its top card is the
/// zone contents' first card, as with a library (121.1). 701.51c's “doesn’t trigger” half is
/// met by construction: the opening trigger (`OPEN_AN_ATTRACTION`) reads the performed move
/// caused by this event, so a move replaced before it happens never matches. An empty
/// Attraction deck moves nothing and writes no `Did<OpenAttraction>` (701.51a's deck is a
/// precondition, not a zone the move can fail into). `r603_2` already queues the ENTER triggers
/// of the opening move, because the opening is a `MoveToZone` like any other. Known difference:
/// `Did<OpenAttraction>` is written when the move is announced, so a prevented opening is still
/// recorded as done (701.51b: opening is the move itself).
///
/// Triggers of the opening move (enters-the-battlefield and “opens an Attraction” ones alike)
/// are queued once, by `r603_2_r603_6a` reading the performed `MoveToZone` (603.2c: one trigger
/// per event).
pub fn r701_51a_r701_51b_r701_51c_open_attraction() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::OpenAttraction>::resolved_by(open_the_attraction).chain()
}

fn open_the_attraction(
    mut opening: MessageReader<Resolve<events::OpenAttraction>>,
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut did_opened: MessageWriter<Did<events::OpenAttraction>>,
    mut commands: Commands,
    answers: rules::Rules,
) {
    for event in opening.read() {
        let Some(command) = answers.zones.find(COMMAND_ZONE, Some(event.player)) else {
            continue;
        };
        let Some(battlefield) = answers.zones.find(BATTLEFIELD, Some(event.player)) else {
            continue;
        };
        let Some(top) = answers
            .entities
            .get(command)
            .ok()
            .and_then(|zone| zone.get::<zones::ZoneContents>())
            .and_then(|contents| contents.first().copied())
        else {
            continue;
        };
        bevy::log::trace!(
            target: "verdigris::701.51b",
            player = ?event.player,
            top = ?top,
            "open an attraction: top card of the attraction deck onto the battlefield"
        );
        commands.entity(top).insert(cards::Controller(event.player));
        moves.write(Attempt(events::MoveToZone {
            exiled_by: None,
            object: top,
            to: battlefield,
            from: Some(command),
            cause: events::OpenAttraction::ID,
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
        }));
        did_opened.write(Did((**event).clone()));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::COMMAND_ZONE;
    use crate::HAND;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn opening_an_attraction_puts_the_top_card_of_the_attraction_deck_onto_the_battlefield()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DEADBEAT_ATTENDANT])
                .mana_pool(mana![B, 1])
                .attraction_deck([INFORMATION_BOOTH, INFORMATION_BOOTH]),
            P2,
        ]);
        let [deck_top, deck_second] =
            game.player(p1).cards_in(COMMAND_ZONE).exactly::<2>(INFORMATION_BOOTH)?;
        let [attendant_card] = game.player(p1).cards_in(HAND).exactly::<1>(DEADBEAT_ATTENDANT)?;
        game.play([p1.cast(attendant_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let [booth] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(INFORMATION_BOOTH)?;
        assert!(
            game.moved(deck_top).to(BATTLEFIELD).of(p1),
            "701.51b: the top card of the attraction deck is opened"
        );
        assert!(
            game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(INFORMATION_BOOTH)?[0]
                == deck_second,
            "701.51b: the rest of the attraction deck stays in the command zone"
        );
        assert!(
            game.card(booth).is_in(BATTLEFIELD).of(p1),
            "110.2a: the opened attraction enters under its opener's control"
        );
        Ok(())
    }

    #[test]
    fn an_artifact_enter_trigger_fires_once_when_an_attraction_opens() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DEADBEAT_ATTENDANT])
                .mana_pool(mana![B, 1])
                .battlefield([FATEFUL_DISCOVERY])
                .attraction_deck([INFORMATION_BOOTH, INFORMATION_BOOTH]),
            P2,
        ]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(DEADBEAT_ATTENDANT)?;

        game.play([p1.cast(card).pass_priority(), p2.pass_priority()])?;
        for _ in 0..4 {
            if game.pending_choice().is_some() || game.stack().count() == 0 {
                break;
            }
            game.play([p1.pass_priority(), p2.pass_priority()])?;
        }

        assert!(
            game.pending_choice().is_none(),
            "603.3b: one trigger, nothing to order"
        );
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            1,
            "603.2c: one trigger per event, so one card drawn"
        );
        Ok(())
    }

    #[test]
    fn deadbeat_attendant_has_its_printed_1_1() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([DEADBEAT_ATTENDANT]).mana_pool(mana![B, 1]), P2]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(DEADBEAT_ATTENDANT)?;

        game.play([p1.cast(card).pass_priority(), p2.pass_priority()])?;

        let [attendant] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DEADBEAT_ATTENDANT)?;
        assert_eq!(game.pt(attendant), Some(crate::pt!(1, 1)));
        Ok(())
    }
}
