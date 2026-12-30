use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use magic_vocabulary::events;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::logic::event_args::EventArgs;
use magic_vocabulary::terms;

use crate::history;
use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedEvent {
    pub id: terms::EventId,
    pub args: Vec<(terms::ArgId, logic::ArgValue)>,
    pub source: Option<Entity>,
}

impl RecordedEvent {
    #[must_use]
    pub fn from_rows(
        id: terms::EventId,
        rows: &[history::HappenedRow],
        source: Option<Entity>,
    ) -> Self {
        let mut args: Vec<(terms::ArgId, logic::ArgValue)> = Vec::new();
        for row in rows {
            let arg = terms::ArgId(row.arg);
            let entities: Vec<Entity> = match row.value {
                frogmyr::Value::Entity(bits) => vec![Entity::from_bits(bits)],
                frogmyr::Value::Sym(_) | frogmyr::Value::Int(_) => Vec::new(),
            };
            if let Some((_, found)) = args.iter_mut().find(|(name, _)| *name == arg) {
                match found {
                    logic::ArgValue::Entities(all) => all.extend(entities),
                    logic::ArgValue::Entity(first) => {
                        let mut all = vec![*first];
                        all.extend(entities);
                        *found = logic::ArgValue::Entities(all);
                    }
                    logic::ArgValue::ObjectOrPlayer(first) => {
                        let mut all = vec![first.entity()];
                        all.extend(entities);
                        *found = logic::ArgValue::Entities(all);
                    }
                    logic::ArgValue::Player(_)
                    | logic::ArgValue::Amount(_)
                    | logic::ArgValue::Event(_)
                    | logic::ArgValue::Counter(_) => {}
                }
                continue;
            }
            let value = match row.value {
                frogmyr::Value::Entity(bits) => logic::ArgValue::Entity(Entity::from_bits(bits)),
                frogmyr::Value::Int(amount) => {
                    logic::ArgValue::Amount(u32::try_from(amount).unwrap_or(0))
                }
                frogmyr::Value::Sym(symbol) => logic::ArgValue::Event(terms::EventId(symbol)),
            };
            args.push((arg, value));
        }
        Self { id, args, source }
    }
}

impl EventArgs for RecordedEvent {
    fn arg(&self, id: terms::ArgId) -> Option<logic::ArgValue> {
        if let Some((_, value)) = self.args.iter().find(|(found, _)| *found == id) {
            return Some(value.clone());
        }
        if id == events::AbilityContext::SPELL_OR_ABILITY {
            return self.source.map(logic::ArgValue::Entity);
        }
        None
    }

    #[rustfmt::skip]
    fn args() -> &'static [terms::ArgId] { &[] }
}

impl Event for RecordedEvent {
    const ID: terms::EventId = terms::EventId("");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(terms::ArgId(""));

    #[rustfmt::skip]
    fn event_id(&self) -> terms::EventId { self.id }
}

impl RecordedEvent {
    #[must_use]
    pub fn arg_entity(&self, answers: &rules::Rules, reference: terms::ArgRef) -> Option<Entity> {
        match answers.resolve(reference, self) {
            Some(logic::ArgValue::Entity(entity)) => Some(entity),
            Some(logic::ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
            Some(logic::ArgValue::Player(player)) => Some(*player),
            _ => None,
        }
    }
}

#[atomic_delegates]
impl RecordedEvent {
    #[must_use]
    pub fn objects_at_event(
        answers: &rules::Rules,
        history: &history::GameHistory,
        event_id: terms::EventId,
        seq: u32,
        recorded: Entity,
    ) -> Vec<Entity> {
    }

    #[must_use]
    pub fn matches_definition<E: Event>(
        &self,
        answers: &rules::Rules,
        provided: &terms::ProvidedEvent,
        outer: &E,
        viewpoint: Option<Entity>,
        subject: Entity,
        seq: u32,
    ) -> bool {
    }
}

impl RecordedEvent {
    #[must_use]
    pub fn rows_for_seq(history: &history::GameHistory, seq: u32) -> Vec<history::HappenedRow> {
        let rows = history.happened_rows.iter().filter(|row| row.seq == seq);
        rows.copied().collect()
    }

    #[must_use]
    pub fn seqs_in_window(
        history: &history::GameHistory,
        event_id: terms::EventId,
        current_turn: Option<u32>,
    ) -> Vec<u32> {
        let mut seqs = Vec::new();
        for row in &history.happened_rows {
            if current_turn.is_none_or(|current| row.turn == current)
                && row.event == *event_id
                && !seqs.contains(&row.seq)
            {
                seqs.push(row.seq);
            }
        }
        seqs
    }
}
