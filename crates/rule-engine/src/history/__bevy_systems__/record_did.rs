use bevy::prelude::Entity;
use bevy::prelude::MessageReader;
use bevy::prelude::ParamSet;
use bevy::prelude::Query;
use magic_vocabulary::logic::event::Event;

use crate::Did;
use crate::events;
use crate::history;
use crate::rules;
use crate::zones;

pub fn record_did<E: Event>(
    mut did: MessageReader<Did<E>>,
    mut sets: ParamSet<(rules::Rules, Query<&mut history::GameHistory>)>,
) {
    let answers = sets.p0();
    let turn = answers.state.single().map_or(0, |state| state.turn.number);
    let zone_name = |zone: zones::ZoneName| match zone {
        zones::ZoneName::Library => "Library",
        zones::ZoneName::Hand => "Hand",
        zones::ZoneName::Battlefield => "Battlefield",
        zones::ZoneName::Graveyard => "Graveyard",
        zones::ZoneName::Exile => "Exile",
        zones::ZoneName::Stack => "Stack",
        zones::ZoneName::Command => "Command",
    };
    let zone_of = |entity: Entity| -> Option<zones::ZoneName> {
        let found = answers.entities.get(entity).ok()?;
        #[rustfmt::skip]
        let in_zone = found.get::<zones::InZone>().copied().or_else(|| found.get::<zones::LeftZone>().copied().and_then(|left| answers.entities.get(*left).ok()?.get::<zones::InZone>().copied()))?;
        answers.zones.get(*in_zone).ok().map(|(_, zone, _)| *zone)
    };
    let mut argued_all: Vec<Vec<(rules::ArgId, rules::ArgValue)>> = Vec::new();
    let mut rows_all: Vec<Vec<history::WasRow>> = Vec::new();
    let is_move = E::ID == events::MoveToZone::ID;
    for message in did.read() {
        bevy::log::trace!(
            target: "verdigris::event",
            step = "did",
            event = ?E::ID,
            "event step"
        );
        let mut argued: Vec<(rules::ArgId, rules::ArgValue)> = Vec::new();
        for id in E::args() {
            if let Some(value) = message.arg(*id) {
                argued.push((*id, value));
            }
        }
        let from_zone = is_move
            .then(|| message.arg(events::MoveToZone::FROM))
            .flatten()
            .and_then(|value| value.entity())
            .and_then(|from| answers.zones.get(from).ok())
            .map(|(_, zone, _)| *zone);
        let mut rows: Vec<history::WasRow> = Vec::new();
        for (id, value) in &argued {
            let members: Vec<Entity> = match value {
                rules::ArgValue::Entity(entity) => vec![*entity],
                rules::ArgValue::ObjectOrPlayer(found) => vec![found.entity()],
                rules::ArgValue::Entities(entities) => entities.clone(),
                rules::ArgValue::Player(_)
                | rules::ArgValue::Amount(_)
                | rules::ArgValue::Event(_)
                | rules::ArgValue::Counter(_) => Vec::new(),
            };
            for entity in members {
                if let Some(power_toughness) = answers.characteristics(entity, true).power_toughness
                {
                    rows.push(history::WasRow {
                        seq: 0,
                        entity: entity.to_bits(),
                        characteristic: "Power",
                        value: frogmyr::Value::Int(i64::from(power_toughness.power)),
                    });
                    rows.push(history::WasRow {
                        seq: 0,
                        entity: entity.to_bits(),
                        characteristic: "Toughness",
                        value: frogmyr::Value::Int(i64::from(power_toughness.toughness)),
                    });
                }
                let zone = if is_move && *id == events::MoveToZone::OBJECT {
                    from_zone
                } else {
                    zone_of(entity)
                };
                if let Some(zone) = zone {
                    rows.push(history::WasRow {
                        seq: 0,
                        entity: entity.to_bits(),
                        characteristic: "Zone",
                        value: frogmyr::Value::Sym(zone_name(zone)),
                    });
                }
                if E::ID == events::DealDamage::ID && *id == events::DealDamage::SOURCE {
                    rows.extend(answers.deal_damage_source_rows(entity));
                }
            }
        }
        argued_all.push(argued);
        rows_all.push(rows);
    }
    let mut histories = sets.p1();
    let Ok(mut history) = histories.single_mut() else {
        return;
    };
    for (argued, mut rows) in argued_all.into_iter().zip(rows_all) {
        let seq = history.record(turn, E::ID, &argued);
        for row in &mut rows {
            row.seq = seq;
        }
        history.was_rows.extend(rows);
    }
}
