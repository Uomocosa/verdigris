use bevy::prelude::Entity;

use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;

pub fn turn_face_up_legality(
    answers: &rules::Rules,
    permanent: Entity,
    player: players::PlayerId,
) -> rules::Legality {
    let mut why: Vec<rules::Why> = Vec::new();
    let holder = answers.state.single().ok().and_then(|state| state.priority.holder);
    if holder != Some(player) {
        why.push(rules::Why::Restriction(events::turn_face_up::NO_PRIORITY));
    }
    let Ok(found) = answers.entities.get(permanent) else {
        return rules::Legality::Illegal(vec![rules::Why::Restriction(
            events::turn_face_up::NOT_FACE_DOWN,
        )]);
    };
    if found.get::<cards::FaceDown>().is_none() {
        why.push(rules::Why::Restriction(events::turn_face_up::NOT_FACE_DOWN));
    }
    if found.get::<cards::PhasedOut>().is_some() {
        why.push(rules::Why::NotPerformable);
    }
    let controlled =
        found.get::<cards::Controller>().is_some_and(|controller| **controller == player);
    if !controlled {
        why.push(rules::Why::Restriction(
            events::turn_face_up::NOT_CONTROLLED,
        ));
    }
    let on_battlefield = found
        .get::<zones::InZone>()
        .is_some_and(|in_zone| answers.zones.contains(zones::ZoneName::Battlefield, **in_zone));
    if !on_battlefield {
        why.push(rules::Why::Restriction(
            events::turn_face_up::NOT_A_PERMANENT,
        ));
    }
    let cost = answers
        .definitions
        .get(permanent)
        .ok()
        .and_then(|definition| definition.face_down_abilities().into_iter().next())
        .map(|ability| ability.turn_up_cost);
    let Some(cost) = cost else {
        why.push(rules::Why::Restriction(events::turn_face_up::NO_MORPH_COST));
        return rules::Legality::Illegal(why);
    };
    if cost.variable > 0 {
        why.push(rules::Why::NotPerformable);
        return rules::Legality::Illegal(why);
    }
    let mut pool = answers
        .entities
        .get(*player)
        .ok()
        .and_then(|found| found.get::<cards::ManaPool>().copied())
        .unwrap_or_default();
    if !pool.pay(cost) {
        why.push(rules::Why::Restriction(events::turn_face_up::CANNOT_PAY));
    }
    if why.is_empty() {
        rules::Legality::Legal
    } else {
        rules::Legality::Illegal(why)
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::testing::*;

    use super::turn_face_up_legality;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                turn_face_up_legality(&answers.rules, *forest, p1.id),
                crate::rules::Legality::Illegal(vec![
                    crate::rules::Why::Restriction(crate::events::turn_face_up::NOT_FACE_DOWN),
                    crate::rules::Why::Restriction(crate::events::turn_face_up::NOT_CONTROLLED),
                    crate::rules::Why::Restriction(crate::events::turn_face_up::NOT_A_PERMANENT),
                    crate::rules::Why::Restriction(crate::events::turn_face_up::NO_MORPH_COST),
                ]),
                "a face-up card in hand cannot be turned face up and has no morph cost"
            );
        })
        .unwrap();
        Ok(())
    }
}
