use magic_vocabulary::logic::event::Event;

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
    use magic_vocabulary::logic::EventWithSource;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::OPPONENT;
    use crate::PLAYER;
    use crate::events;
    use crate::mana;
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
                let once = rules::EventPattern::Count {
                    of: Box::new(rules::EventPattern::Cast { caster: PLAYER }),
                    comparison: rules::Comparison::OrMore(1),
                };
                assert!(eval_happened(
                    &answers,
                    &once,
                    rules::Window::ThisTurn,
                    &probe,
                    None
                ));
                let twice = rules::EventPattern::Count {
                    of: Box::new(rules::EventPattern::Cast { caster: PLAYER }),
                    comparison: rules::Comparison::OrMore(2),
                };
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
        let within = rules::happened(
            magic_vocabulary::DEAL_DAMAGE
                & magic_vocabulary::logic::Filter::from(OPPONENT).of(events::DealDamage::RECIPIENT),
        )
        .within(rules::Window::ThisTurn);
        let pattern = within.pattern.clone();
        let window = within.window;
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
