#[cfg(test)]
use magic_vocabulary::logic::event::Event;

use crate::BATTLEFIELD;
use crate::COMMAND_ZONE;
use crate::FACE_DOWN_CONSPIRACY;
use crate::HAND;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::turns;

#[test]
fn a_face_down_conspiracy_grants_no_haste_until_it_is_turned_face_up() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hidden_agenda(IMMEDIATE_ACTION, "Grizzly Bears")
            .hand([GRIZZLY_BEARS])
            .mana_pool(mana![1, G]),
        P2,
    ]);
    let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    let [conspiracy] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(IMMEDIATE_ACTION)?;

    game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    assert!(
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])
        .is_err()
    );
    assert!(
        game.last_rejection().is_some(),
        "315.5: a face-down conspiracy’s static abilities do not affect the game"
    );

    game.play([p1.turn_conspiracy_face_up(conspiracy)])?;
    let [conspiracy_now] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(IMMEDIATE_ACTION)?;
    assert!(
        !game
            .get::<cards::Designations>(*conspiracy_now)
            .is_some_and(|held| held.contains(FACE_DOWN_CONSPIRACY)),
        "702.106c: turn a face-down conspiracy card you control in the command zone face up"
    );

    game.play([p1.declare_attackers([bears])])?;
    assert!(
        game.is_attacking(bears),
        "702.106d: creatures with the chosen name have haste once revealed"
    );
    Ok(())
}

#[test]
fn only_the_first_chosen_name_counts_for_a_hidden_agenda_card() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.double_agenda(IMMEDIATE_ACTION, ["Grizzly Bears", "Walking Corpse"])
            .hand([WALKING_CORPSE])
            .mana_pool(mana![1, B]),
        P2,
    ]);
    let [conspiracy] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(IMMEDIATE_ACTION)?;
    let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;

    game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
    let [corpse] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
    game.play([
        p1.turn_conspiracy_face_up(conspiracy).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
    ])?;
    assert!(
        game.play([p1.declare_attackers([corpse])]).is_err(),
        "702.106a: hidden agenda secretly chooses a (one) card name; the second name was never chosen"
    );
    assert!(game.last_rejection().is_some());
    Ok(())
}

#[test]
fn a_card_without_hidden_agenda_is_not_turned_face_down() -> TestResult {
    let (game, [p1, _p2]) = MockGame::new([P1.hidden_agenda(GRIZZLY_BEARS, "Grizzly Bears"), P2]);
    let [bears] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
    assert!(
        !game
            .get::<cards::Designations>(*bears)
            .is_some_and(|held| held.contains(FACE_DOWN_CONSPIRACY)),
        "702.106a: only a conspiracy card with hidden agenda is turned face down as it is put into the command zone"
    );
    assert!(
        game.get::<cards::HiddenAgendaNames>(*bears).is_none(),
        "702.106a: no name is secretly chosen for a card without hidden agenda"
    );
    Ok(())
}

#[test]
fn face_down_conspiracies_are_revealed_at_the_end_of_the_game() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hidden_agenda(IMMEDIATE_ACTION, "Grizzly Bears"), P2]);

    game.play([p2.concede()])?;

    let [conspiracy] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(IMMEDIATE_ACTION)?;
    assert!(
        !game
            .get::<cards::Designations>(*conspiracy)
            .is_some_and(|held| held.contains(FACE_DOWN_CONSPIRACY)),
        "702.106e: at the end of each game, all face-down conspiracy cards must be revealed to all players"
    );
    let _ = conspiracy;
    Ok(())
}

#[test]
fn face_down_conspiracies_are_revealed_when_their_player_leaves_the_game() -> TestResult {
    let (mut game, [p1, _p2, _p3]) =
        MockGame::new([P1.hidden_agenda(IMMEDIATE_ACTION, "Grizzly Bears"), P2, P3]);

    game.play([p1.concede()])?;

    let revealed = game
        .did_rows::<crate::events::TurnFaceUp>()
        .iter()
        .filter(|row| {
            row.event == *crate::events::TurnFaceUp::ID
                && row.arg == *crate::events::TurnFaceUp::PERMANENT
        })
        .count();
    assert_eq!(
        revealed, 1,
        "702.106e: if a player leaves the game, all face-down conspiracy cards controlled by that player must be revealed to all players"
    );
    Ok(())
}
