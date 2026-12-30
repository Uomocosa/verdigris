use bevy::prelude::Entity;
use frogmyr::Value;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::logic::event_args::EventArgs;
use magic_vocabulary::terms::Window;

use crate::events;
use crate::history;
use crate::players;
use crate::rules;

pub fn happened_count<E: Event>(
    answers: &rules::Rules,
    pattern: &rules::EventPattern,
    window: rules::Window,
    event: &E,
    viewpoint: Option<Entity>,
    before: Option<u32>,
) -> Option<i32> {
    #[rustfmt::skip]
    let (current, active, current_step) = answers.state.single().map_or((0, None, None), |state| (state.turn.number, Some(state.turn.active), Some(state.turn.step)));
    let you =
        answers.resolve(rules::ArgRef::from(rules::YOU), event).and_then(|value| value.player());
    let Ok(history) = answers.history.single() else {
        return None;
    };
    #[rustfmt::skip]
    let now = history::Now { you, active, step: current_step, turn: current };
    let window_start = history.window_start(window, now);
    let spans_turns = matches!(window, Window::SinceBeginningOfYourLast(_) | Window::Ever);
    let bound = before.unwrap_or(u32::MAX);
    let mut inner = pattern;
    while let rules::EventPattern::Count { of, .. } = inner {
        inner = of;
    }
    match inner {
        rules::EventPattern::Cast { caster } => {
            let pinned = if E::args() == events::Cast::args() {
                event.arg(events::Cast::CASTER).and_then(|value| value.player())
            } else if E::args() == events::Play::args() {
                event.arg(events::Play::PLAYER).and_then(|value| value.player())
            } else {
                None
            };
            let you = answers
                .resolve(rules::ArgRef::from(rules::YOU), event)
                .and_then(|value| value.player());
            #[rustfmt::skip]
            let wanted: Vec<players::PlayerId> = pinned.map_or_else(|| answers.players_in_game(*caster, you), |player| vec![player]);
            let mut casts = 0i32;
            for row in &history.happened_rows {
                if row.seq < window_start
                    || row.seq >= bound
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
            Some(casts)
        }
        rules::EventPattern::Died { subject } => Some(answers.died_count(
            history,
            subject,
            event,
            current,
            window_start,
            spans_turns,
            bound,
        )),
        rules::EventPattern::Provided(provided) => {
            if let Some(delegated) = rules::Rules::delegated_pattern(provided) {
                return happened_count(answers, &delegated, window, event, viewpoint, before);
            }
            let source = answers.spell_entity(event);
            let definition: magic_vocabulary::logic::Definition =
                magic_vocabulary::logic::Definition::from(provided.definition.clone());
            let mut count = 0i32;
            for (event_id, holder) in definition.events() {
                let windowed = (!spans_turns).then_some(current);
                for seq in history::RecordedEvent::seqs_in_window(history, event_id, windowed) {
                    if seq < window_start || seq >= bound {
                        continue;
                    }
                    let rows = history::RecordedEvent::rows_for_seq(history, seq);
                    let recorded = history::RecordedEvent::from_rows(event_id, &rows, source);
                    let Some(subject) = recorded.arg_entity(answers, holder) else {
                        continue;
                    };
                    let provided = answers
                        .snapshot_subject(provided, history, event_id, seq, subject, you, source);
                    if recorded
                        .matches_definition(answers, &provided, event, viewpoint, subject, seq)
                    {
                        count = count.saturating_add(1);
                    }
                }
            }
            Some(count)
        }
        rules::EventPattern::Count { .. } | rules::EventPattern::Never => None,
    }
}

// no test_usage necessary
