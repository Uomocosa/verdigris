use bevy::prelude::Entity;

use crate::cards;
use crate::history;
use crate::rules;

pub fn deal_damage_source_rows(answers: &rules::Rules, entity: Entity) -> Vec<history::WasRow> {
    let mut rows: Vec<history::WasRow> = Vec::new();
    let snapshot = answers.characteristics(entity, true);
    let controller = answers
        .entities
        .get(entity)
        .ok()
        .and_then(|found| found.get::<cards::Controller>().copied())
        .map(|controller| *controller)
        .or(snapshot.controller);
    if let Some(controller) = controller {
        rows.push(history::WasRow {
            seq: 0,
            entity: entity.to_bits(),
            characteristic: "Controller",
            value: frogmyr::Value::Entity(controller.to_bits()),
        });
    }
    for card_type in &snapshot.types {
        rows.push(history::WasRow {
            seq: 0,
            entity: entity.to_bits(),
            characteristic: "CardType",
            value: frogmyr::Value::Sym(match card_type {
                cards::CardType::Creature => "Creature",
                cards::CardType::Instant => "Instant",
                cards::CardType::Sorcery => "Sorcery",
                cards::CardType::Land => "Land",
                cards::CardType::Artifact => "Artifact",
                cards::CardType::Enchantment => "Enchantment",
                cards::CardType::Planeswalker => "Planeswalker",
                cards::CardType::Conspiracy => "Conspiracy",
                cards::CardType::Kindred => "Kindred",
            }),
        });
    }
    for subtype in &snapshot.subtypes.listed {
        rows.push(history::WasRow {
            seq: 0,
            entity: entity.to_bits(),
            characteristic: "Subtype",
            value: frogmyr::Value::Sym(subtype),
        });
    }
    if answers.entities.get(entity).is_ok_and(|found| found.get::<cards::Commander>().is_some()) {
        rows.push(history::WasRow {
            seq: 0,
            entity: entity.to_bits(),
            characteristic: "Commander",
            value: frogmyr::Value::Sym("true"),
        });
    }
    if snapshot.subtypes.is_every_creature_type {
        rows.push(history::WasRow {
            seq: 0,
            entity: entity.to_bits(),
            characteristic: "EveryCreatureType",
            value: frogmyr::Value::Sym("true"),
        });
    }
    rows
}

// no test_usage necessary
