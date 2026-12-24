use vocabulary::logic::event::Event;

use crate::rules;

pub fn eval_happened<E: Event>(
    answers: &rules::Rules,
    pattern: &rules::EventPattern,
    window: rules::Window,
    event: &E,
    viewpoint: Option<bevy::prelude::Entity>,
) -> bool {
    #[rustfmt::skip]
    let comparison = match pattern { rules::EventPattern::Count { comparison, .. } => comparison.clone(), _ => rules::Comparison::OrMore(1) };
    answers
        .happened_count(pattern, window, event, viewpoint, None)
        .is_some_and(|count| comparison.holds(count))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use vocabulary::logic::EventWithSource;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::OPPONENT;
    use crate::PLAYER;
    use crate::events;
    use crate::mana;
    use crate::player;
    use crate::rules;
    use crate::testing::*;

    use super::eval_happened;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        let [stacked] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        let probe = TestRule {
            attacker: *stacked,
            player: p1.id,
        };
        let candidate = events::Cast {
            spell: *stacked,
            caster: p1.id,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let once = rules::cast_by(PLAYER).count().is(rules::Value(1).or_more());
                assert!(eval_happened(
                    &answers,
                    &once,
                    rules::Window::ThisTurn,
                    &probe,
                    None
                ));
                let twice = rules::cast_by(PLAYER).count().is(rules::Value(2).or_more());
                assert!(!eval_happened(
                    &answers,
                    &twice,
                    rules::Window::ThisTurn,
                    &probe,
                    None
                ));
                assert!(eval_happened(
                    &answers,
                    &twice,
                    rules::Window::ThisTurn,
                    &candidate,
                    None
                ));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_past_event_is_checked_against_its_definition() -> TestResult {
        let condition = rules::happened(
            vocabulary::DEAL_DAMAGE
                & (player() & rules::controlled_by(OPPONENT)).of(events::DealDamage::RECIPIENT),
        )
        .this_turn();
        let rules::Condition::Happened(pattern, window) = condition else {
            panic!("happened builds a Happened condition");
        };
        for damaged_player_is_opponent in [true, false] {
            let (mut game, [p1, p2]) = MockGame::new([
                P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]).battlefield([GRIZZLY_BEARS]),
                P2,
            ]);
            let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
            let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
            if damaged_player_is_opponent {
                game.play([
                    p1.cast(bolt).targeting(p2).pass_priority(),
                    p2.pass_priority(),
                ])?;
            } else {
                game.play([
                    p1.cast(bolt).targeting(p1).pass_priority(),
                    p2.pass_priority(),
                ])?;
            }
            let viewed = EventWithSource {
                event: events::AbilityContext {
                    spell_or_ability: *bears,
                },
                source: *bears,
                pair: None,
            };
            let expected = damaged_player_is_opponent;
            let probe = pattern.clone();
            game.app
                .world_mut()
                .run_system_once(move |answers: rules::Rules| {
                    assert_eq!(
                        eval_happened(&answers, &probe, window, &viewed, None),
                        expected
                    );
                })
                .unwrap();
        }
        Ok(())
    }
}
