use std::collections::BTreeSet;

use bevy::prelude::Commands;
use bevy::prelude::Entity;
use bevy::prelude::Query;
use bevy::prelude::ResMut;
use bevy::prelude::With;
use vocabulary::logic::event::Event;

use crate::datalog;
use crate::events;
use crate::rules;

pub fn compile_rules(
    answers: datalog::Answers,
    singletons: Query<Entity, With<datalog::Ruleset>>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
) {
    let Ok(singleton) = singletons.single() else {
        return;
    };
    let mut staged = answers.rulesets.iter().next().cloned().unwrap_or_default();
    let start = staged.revision;
    let mut affected = BTreeSet::new();
    for effect in answers.rules.effects.iter() {
        affected.insert(effect.affected);
    }
    let mut seen = BTreeSet::new();
    let cache = rules::ModificationsCache::new(&answers.rules);
    for entity in answers.rules.entities.iter() {
        let id = entity.id();
        let modifications = cache.of(id);
        if answers.rules.definitions.get(id).is_err()
            && !affected.contains(&id)
            && modifications.is_empty()
        {
            continue;
        }
        seen.insert(id.to_bits());
        for compiled in [
            datalog::Solver::compile_card::<events::Activate>(&answers.rules, id, &modifications),
            datalog::Solver::compile_card::<events::Play>(&answers.rules, id, &modifications),
            datalog::Solver::compile_card::<events::Cast>(&answers.rules, id, &modifications),
            datalog::Solver::compile_card::<events::Attack>(&answers.rules, id, &modifications),
            datalog::Solver::compile_card::<events::DeclareBlocker>(
                &answers.rules,
                id,
                &modifications,
            ),
            datalog::Solver::compile_card::<events::MoveToZone>(&answers.rules, id, &modifications),
        ] {
            match compiled {
                Ok(compiled) => {
                    if compiled.event == *events::Activate::ID {
                        let waived: Vec<&frogmyr::Rule> = compiled
                            .rules
                            .iter()
                            .filter(|rule| *rule.head.rel == *datalog::Solver::WAIVED)
                            .collect();
                        bevy::log::trace!(
                            target: "verdigris::legality",
                            ?id,
                            ?waived,
                            "compiled Activate card waivers"
                        );
                    }
                    staged.compile_source(id, compiled);
                }
                Err(error) => {
                    if !failures.contains(&error) {
                        failures.push(error);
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
