use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query};

use crate::Did;
use crate::FACE_DOWN_CONSPIRACY;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::rules;

const CAUSE: rules::EventId = rules::EventId("116.2j/turn-conspiracy-face-up");

/// 116.2j In a Conspiracy Draft game, turning a face-down conspiracy card in the command zone
/// face up is a special action. A player can take this action any time they have priority. See
/// rule 905.4a.
///
/// # Notes
///
/// 702.106c: “Any time you have priority, you may turn a face-down conspiracy card you
/// control in the command zone face up. This is a special action. Doing so will reveal the
/// chosen name.” The action itself is removing the face-down designation (the card has no
/// characteristics while face down, 315.5b, and no `FaceDown` status to remove); the
/// `Did<TurnFaceUp>` written here is the same outcome `r708_8` writes for a permanent turned
/// face up through the pipeline — permanents turn up through `Attempt<TurnFaceUp>`, this
/// special action performs its own turn-up because a conspiracy card is not a permanent.
pub fn r116_2j_turn_conspiracy_face_up(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut did_turn_face_ups: MessageWriter<Did<events::TurnFaceUp>>,
    mut commands: Commands,
    held: Query<&cards::Designations>,
    rules: rules::Rules,
) {
    for action in actions.read() {
        let actions::Action::TurnConspiracyFaceUp(card) = &action.action else {
            continue;
        };
        let card: Entity = *card;
        let legality =
            datalog::Solver::turn_conspiracy_face_up_legality(&rules, card, action.player);
        if legality != rules::Legality::Legal {
            bevy::log::trace!(
                target: "verdigris::116.2j",
                ?card,
                player = ?action.player,
                ?legality,
                "702.106c: cannot turn this conspiracy card face up"
            );
            rejected.write(actions::Rejected::CannotTurnConspiracyFaceUp { card });
            continue;
        }
        let mut designations = held.get(card).cloned().unwrap_or_default();
        designations.remove(FACE_DOWN_CONSPIRACY);
        bevy::log::trace!(
            target: "verdigris::116.2j",
            ?card,
            player = ?action.player,
            "702.106c: turning a face-down conspiracy card face up, revealing the chosen name"
        );
        commands.entity(card).insert(designations);
        did_turn_face_ups.write(Did(events::TurnFaceUp {
            permanent: card,
            cause: CAUSE,
            counters: Vec::new(),
        }));
    }
}

#[cfg(test)]
mod tests {

    use crate::COMMAND_ZONE;

    use crate::actions;

    use crate::testing::*;

    #[test]
    fn turning_a_conspiracy_face_up_needs_priority() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hidden_agenda(IMMEDIATE_ACTION, "Grizzly Bears"), P2]);
        let [conspiracy] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(IMMEDIATE_ACTION)?;

        game.play([p1.pass_priority()])?;
        game.act(p1, actions::Action::TurnConspiracyFaceUp(*conspiracy))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotTurnConspiracyFaceUp { card: *conspiracy }),
            "116.2j: any time they have priority"
        );
        let _ = p2;
        Ok(())
    }
}
