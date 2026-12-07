use std::collections::BTreeSet;

use bevy::prelude::Commands;
use bevy::prelude::Entity;
use bevy::prelude::Query;
use bevy::prelude::ResMut;
use bevy::prelude::With;

use crate::events;
use crate::legality;
use crate::rules;

pub fn compile_rules(
    answers: rules::Rules,
    singletons: Query<Entity, With<legality::Ruleset>>,
    mut commands: Commands,
    mut failure: ResMut<legality::LegalityFailure>,
) {
    let Ok(singleton) = singletons.single() else {
        return;
    };
    let mut staged = answers.rulesets.iter().next().cloned().unwrap_or_default();
    let start = staged.revision;
    let mut affected = BTreeSet::new();
    for effect in answers.effects.iter() {
        affected.insert(effect.affected);
    }
    let mut seen = BTreeSet::new();
    for entity in answers.entities.iter() {
        let id = entity.id();
        if answers.definitions.get(id).is_err()
            && !affected.contains(&id)
            && answers.mods(id).is_empty()
        {
            continue;
        }
        seen.insert(id.to_bits());
        for compiled in [
            legality::DatalogLegality::compile_card::<events::Play>(&answers, id),
            legality::DatalogLegality::compile_card::<events::Cast>(&answers, id),
            legality::DatalogLegality::compile_card::<events::Attack>(&answers, id),
            legality::DatalogLegality::compile_card::<events::DeclareBlocker>(&answers, id),
            legality::DatalogLegality::compile_card::<events::MoveToZone>(&answers, id),
        ] {
            match compiled {
                Ok(compiled) => staged.compile_source(id, compiled),
                Err(error) => {
                    if !failure.contains(&error) {
                        failure.push(error);
                    }
                }
            }
        }
    }
    let stored: Vec<u64> = staged.cards.keys().copied().collect();
    for key in stored {
        if !seen.contains(&key) {
            staged.remove_source(Entity::from_bits(key));
        }
    }
    if staged.revision != start {
        commands.entity(singleton).insert(staged);
    }
}
