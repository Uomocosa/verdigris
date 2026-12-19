use bevy::prelude::Entity;
use frogmyr::Value;
use vocabulary::logic::event::Event;
use vocabulary::logic::event_args::EventArgs;
use vocabulary::terms::Window;

use crate::events;
use crate::history;
use crate::players;
use crate::rules;

pub fn eval_happened<E: Event>(
    answers: &rules::Rules,
    pattern: &rules::EventPattern,
    window: rules::Window,
    event: &E,
    viewpoint: Option<Entity>,
) -> bool {
    #[rustfmt::skip]
    let (current, active, current_step) = answers.state.single().map_or((0, None, None), |state| (state.turn.number, Some(state.turn.active), Some(state.turn.step)));
    let you = answers.resolve(rules::YOU, event).and_then(|value| value.player());
    let Ok(history) = answers.history.single() else {
        return false;
    };
    #[rustfmt::skip]
    let now = history::Now { you, active, step: current_step, turn: current };
    let window_start = history.window_start(window, now);
    let spans_turns = matches!(window, Window::SinceBeginningOfYourLast(_) | Window::Ever);
    let mut inner = pattern;
    while let rules::EventPattern::Count { of, .. } = inner {
        inner = of;
    }
    #[rustfmt::skip]
    let comparison = match pattern { rules::EventPattern::Count { comparison, .. } => comparison.clone(), _ => rules::Comparison::OrMore(1) };
    match inner {
        rules::EventPattern::Cast { caster } => {
            let pinned = if E::args() == events::Cast::args() {
                event.arg(events::Cast::CASTER).and_then(|value| value.player())
            } else if E::args() == events::Play::args() {
                event.arg(events::Play::PLAYER).and_then(|value| value.player())
            } else {
                None
            };
            let you = answers.resolve(rules::YOU, event).and_then(|value| value.player());
            #[rustfmt::skip]
            let wanted: Vec<players::PlayerId> = pinned.map_or_else(|| answers.players_in_game(*caster, you), |player| vec![player]);
            let mut casts = 0i32;
            for row in &history.happened_rows {
                if row.seq < window_start
                    || (!spans_turns && row.turn != current)
                    || row.event != *events::Cast::ID
                    || row.arg != *events::Cast::CASTER
                {
                    continue;
                }
                #[rustfmt::skip]
                let Value::Entity(bits) = row.value else { continue; };
                if wanted.iter().any(|player| player.to_bits() == bits) {
                    casts = casts.saturating_add(1);
                }
            }
            if pinned.is_some() && E::args() == events::Cast::args() {
                casts = casts.saturating_add(1);
            }
            comparison.holds(casts)
        }
        rules::EventPattern::Died { subject } => {
            let mut deaths = 0i32;
            for row in &history.happened_rows {
                if row.seq < window_start
                    || (!spans_turns && row.turn != current)
                    || row.event != *events::MoveToZone::ID
                    || row.arg != *events::MoveToZone::OBJECT
                {
                    continue;
                }
                #[rustfmt::skip]
                let Value::Entity(bits) = row.value else { continue; };
                #[rustfmt::skip]
                let from_battlefield = history.was_rows.iter().any(|was| was.seq == row.seq && was.entity == bits && was.characteristic == "Zone" && was.value == Value::Sym("Battlefield"));
                if !from_battlefield {
                    continue;
                }
                if answers.eval_for_trigger(subject, event, Some(Entity::from_bits(bits))) {
                    deaths = deaths.saturating_add(1);
                }
            }
            comparison.holds(deaths)
        }
        rules::EventPattern::Provided(provided) => {
            let source = event
                .arg(events::AbilityContext::SPELL_OR_ABILITY)
                .and_then(|value| value.entity());
            let definition: vocabulary::logic::Definition =
                vocabulary::logic::Definition::from(provided.definition.clone());
            let mut count = 0i32;
            for (event_id, holder) in definition.events() {
                let windowed = (!spans_turns).then_some(current);
                for seq in history::RecordedEvent::seqs_in_window(history, event_id, windowed) {
                    if seq < window_start {
                        continue;
                    }
                    let rows = history::RecordedEvent::rows_for_seq(history, seq);
                    let recorded = history::RecordedEvent::from_rows(event_id, &rows, source);
                    let Some(subject) = recorded.arg_entity(answers, holder) else {
                        continue;
                    };
                    if recorded
                        .matches_definition(answers, provided, event, viewpoint, subject, seq)
                    {
                        count = count.saturating_add(1);
                    }
                }
            }
            comparison.holds(count)
        }
        rules::EventPattern::Count { .. } | rules::EventPattern::Never => false,
    }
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
