use bevy::prelude::Entity;

use crate::FACE_DOWN_CONSPIRACY;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;

pub fn turn_conspiracy_face_up_legality(
    answers: &rules::Rules,
    card: Entity,
    player: players::PlayerId,
) -> rules::Legality {
    let mut why: Vec<rules::Why> = Vec::new();
    let state = answers.state.single().ok();
    let holder = state.and_then(|state| state.priority.holder);
    if holder != Some(player) {
        why.push(rules::Why::Restriction(
            events::turn_face_up::CONSPIRACY_NO_PRIORITY,
        ));
    }
    let Ok(found) = answers.entities.get(card) else {
        return rules::Legality::Illegal(
            why.into_iter()
                .chain([
                    rules::Why::Restriction(events::turn_face_up::NOT_FACE_DOWN_CONSPIRACY),
                    rules::Why::Restriction(events::turn_face_up::NOT_OWNED_CONSPIRACY),
                ])
                .collect(),
        );
    };
    let face_down_conspiracy =
        found.get::<cards::Designations>().is_some_and(|held| held.contains(FACE_DOWN_CONSPIRACY));
    let in_command_zone = found.get::<zones::InZone>().is_some_and(|in_zone| {
        answers.zones.find(zones::ZoneName::Command, Some(player)) == Some(**in_zone)
    });
    if !face_down_conspiracy || !in_command_zone {
        why.push(rules::Why::Restriction(
            events::turn_face_up::NOT_FACE_DOWN_CONSPIRACY,
        ));
    }
    let owned = found.get::<cards::Owner>().is_some_and(|owner| **owner == player);
    if !owned {
        why.push(rules::Why::Restriction(
            events::turn_face_up::NOT_OWNED_CONSPIRACY,
        ));
    }
    if why.is_empty() {
        rules::Legality::Legal
    } else {
        rules::Legality::Illegal(why)
    }
}

#[cfg(test)]
mod tests {
    use crate::COMMAND_ZONE;
    use crate::rules;
    use crate::testing::*;

    use super::turn_conspiracy_face_up_legality;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hidden_agenda(IMMEDIATE_ACTION, "Grizzly Bears"), P2]);
        let [conspiracy] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(IMMEDIATE_ACTION)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                turn_conspiracy_face_up_legality(&answers.rules, *conspiracy, p1.id),
                rules::Legality::Legal,
                "116.2j: any time they have priority"
            );
        })
        .unwrap();
        Ok(())
    }
}
