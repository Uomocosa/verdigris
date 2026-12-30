use bevy::prelude::Entity;
use magic_vocabulary::terms;

use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn restrictions_apply(
    answers: &datalog::Answers,
    modifications: &rules::ModificationsCache<'_, '_, '_>,
    spell: Entity,
    target: Entity,
) -> bool {
    let chosen = if answers
        .rules
        .entities
        .get(target)
        .is_ok_and(|found| found.get::<players::Player>().is_some())
    {
        terms::ObjectOrPlayer::Player(terms::PlayerId(target))
    } else {
        terms::ObjectOrPlayer::Object(target)
    };
    let event = events::BecomeTarget {
        target: chosen,
        targeted_by: spell,
    };
    for change in datalog::Solver::holder_changes(
        &answers.rules,
        modifications,
        &event,
        rules::Target::event::<events::BecomeTarget>(),
    ) {
        let rules::Change::Restrict { restriction, .. } = change else {
            continue;
        };
        let waived = !restriction.unwaivable
            && datalog::Solver::holder_changes(
                &answers.rules,
                modifications,
                &event,
                rules::Target::Restriction(restriction.id),
            )
            .iter()
            .any(|change| match change {
                rules::Change::AsThough { .. } => true,
                rules::Change::Allow { when, .. } => {
                    answers.rules.eval(&when.bind(&event), &event, None)
                }
                _ => false,
            });
        if !waived && !answers.rules.eval(&restriction.condition.bind(&event), &event, None) {
            bevy::log::trace!(
                target: "verdigris::601.2c",
                ?spell,
                ?target,
                restriction = %restriction.id,
                "601.2c: a restriction on becoming a target applies to this candidate"
            );
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::datalog;
    use crate::rules;
    use crate::testing::*;

    use super::restrictions_apply;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MURDER]),
            P2.battlefield([WHITE_KNIGHT, GRIZZLY_BEARS]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let modifications = rules::ModificationsCache::new(&answers.rules);
                assert!(
                    restrictions_apply(&answers, &modifications, *murder, *knight),
                    "702.16b: protection from black applies while Murder is still in hand"
                );
                assert!(!restrictions_apply(
                    &answers,
                    &modifications,
                    *murder,
                    *bears
                ));
            })
            .unwrap();
        Ok(())
    }
}
