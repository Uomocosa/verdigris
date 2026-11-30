use bevy::prelude::Entity;

use crate::actions;
use crate::cards;
use crate::events;
use crate::legality;
use crate::rules;
use crate::testing;
use crate::turns;
use crate::zones;

pub fn check_datalog_legality_agrees(game: &mut testing::MockGame) -> testing::TestResult {
    let pending = game.app.world().resource::<actions::PendingChoice>();
    if matches!(&**pending, Some(actions::Choice::Pick(_))) {
        return Ok(());
    }
    let step = game.turn().step;
    let active = game.turn().active;
    let Some(result) = game
        .read_rules(|answers, legal| {
        let holder = legal.player?;
        let visible = legality::DatalogLegality::visible_entities(answers, holder);
        let mut disagreements: Vec<String> = Vec::new();
        let mut compare = |label: &str,
                           candidate: Entity,
                           datalog: Result<Option<rules::Legality>, legality::TranslationError>,
                           expected: rules::Legality| {
            match datalog {
                Ok(Some(actual)) if actual != expected => disagreements.push(format!(
                    "{label} {candidate:?} at {step:?}, holder {holder:?}: datalog={actual:?}, rules={expected:?}",
                )),
                Ok(_) => {}
                Err(error) => disagreements.push(format!(
                    "{label} {candidate:?} at {step:?}, holder {holder:?}: datalog error={error:?}, rules={expected:?}",
                )),
            }
        };
        for card in &visible {
            let play = events::Play {
                card: *card,
                player: holder,
            };
            let cast = events::Cast {
                spell: *card,
                caster: holder,
            };
            compare(
                "Play",
                *card,
                legality::DatalogLegality::legality(answers, &play, holder),
                answers.legality(&play),
            );
            compare(
                "Cast",
                *card,
                legality::DatalogLegality::legality(answers, &cast, holder),
                answers.legality(&cast),
            );
        }
        if holder == active && step == turns::Step::DeclareAttackers {
            for card in &visible {
                let attack = events::Attack { attacker: *card };
                compare(
                    "Attack",
                    *card,
                    legality::DatalogLegality::legality(answers, &attack, holder),
                    answers.legality(&attack),
                );
            }
        }
        if step == turns::Step::DeclareBlockers {
            let mut blockers: Vec<Entity> = Vec::new();
            let mut attackers: Vec<Entity> = Vec::new();
            for card in &visible {
                if let Ok(found) = answers.entities.get(*card) {
                    if found.get::<cards::Attacking>().is_some() {
                        attackers.push(*card);
                    }
                    if let Some(in_zone) = found.get::<zones::InZone>()
                        && let Ok((_, zone, _)) = answers.zones.get(**in_zone)
                        && matches!(*zone, zones::Zone::Battlefield)
                    {
                        blockers.push(*card);
                    }
                }
            }
            blockers.sort(); attackers.sort();
            for blocker in &blockers {                for attacker in &attackers {
                    let declare = events::DeclareBlocker {
                        blocker: *blocker,
                        attacker: *attacker,
                    };
                    compare(
                        "Block",
                        *blocker,
                        legality::DatalogLegality::legality(answers, &declare, holder),
                        answers.legality(&declare),
                    );
                }
            }
        }
        Some(if disagreements.is_empty() {
            Ok(())
        } else {
            Err(testing::TestError::OracleDisagreement(disagreements.join("\n")))
        })
    })
    .flatten() else {
        return Ok(());
    };
    result
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::testing::*;

    use super::check_datalog_legality_agrees;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [_forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.app.update();

        check_datalog_legality_agrees(&mut game)?;

        assert!(game.player(p1).cards_in(HAND).has(FOREST));
        Ok(())
    }
}
