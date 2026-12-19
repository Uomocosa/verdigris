use bevy::prelude::Entity;

use crate::THIS;
use crate::events;
use crate::rules;
use crate::zones;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn spell_copy_count<E: Event>(
    performer: &rules::EffectPerformer,
    count: terms::SpellCopyCount,
    context: &rules::EffectContext<'_, E>,
) -> u32 {
    if matches!(count, terms::SpellCopyCount::Once) {
        return 1;
    }
    if let terms::SpellCopyCount::TimesPaid(id) = count {
        return performer.paid_additional_count(context, id, THIS.into());
    }
    let Ok(history) = context.answers.history.single() else {
        return 0;
    };
    let turn = context.answers.state.single().map_or(0, |state| state.turn.number);
    let rows = &history.happened_rows;
    match count {
        terms::SpellCopyCount::Once | terms::SpellCopyCount::TimesPaid(_) => 1,
        terms::SpellCopyCount::Storm => {
            let source_bits = context.source.to_bits();
            let own_seq = rows
                .iter()
                .filter(|row| {
                    row.turn == turn
                        && row.event == *events::Cast::ID
                        && row.arg == "spell"
                        && row.value == frogmyr::Value::Entity(source_bits)
                })
                .map(|row| row.seq)
                .min();
            let Some(own_seq) = own_seq else {
                return 0;
            };
            let mut seqs: Vec<u32> = rows
                .iter()
                .filter(|row| {
                    row.turn == turn
                        && row.event == *events::Cast::ID
                        && row.arg == "spell"
                        && row.seq < own_seq
                })
                .map(|row| row.seq)
                .collect();
            seqs.sort_unstable();
            seqs.dedup();
            u32::try_from(seqs.len()).unwrap_or(u32::MAX)
        }
        terms::SpellCopyCount::Gravestorm => {
            use std::collections::HashMap;
            let mut destinations: HashMap<u32, Entity> = HashMap::new();
            let mut origins: HashMap<u32, Entity> = HashMap::new();
            for row in
                rows.iter().filter(|row| row.turn == turn && row.event == *events::MoveToZone::ID)
            {
                if let frogmyr::Value::Entity(bits) = row.value {
                    let entity = Entity::from_bits(bits);
                    match row.arg {
                        "to" => {
                            destinations.insert(row.seq, entity);
                        }
                        "from" => {
                            origins.insert(row.seq, entity);
                        }
                        _ => {}
                    }
                }
            }
            let zone_name = |zone: Entity| -> Option<zones::ZoneName> {
                context.answers.zones.get(zone).ok().map(|(_, name, _)| *name)
            };
            let amounted = destinations
                .iter()
                .filter(|(seq, to)| {
                    zone_name(**to) == Some(zones::ZoneName::Graveyard)
                        && origins.get(seq).copied().and_then(zone_name)
                            == Some(zones::ZoneName::Battlefield)
                })
                .count();
            u32::try_from(amounted).unwrap_or(u32::MAX)
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use vocabulary::terms;

    use super::spell_copy_count;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let event = events::AbilityContext {
                    spell_or_ability: bevy::prelude::Entity::PLACEHOLDER,
                };
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                assert_eq!(
                    spell_copy_count(
                        &rules::EffectPerformer,
                        terms::SpellCopyCount::Once,
                        &context
                    ),
                    1
                );
                assert_eq!(
                    spell_copy_count(
                        &rules::EffectPerformer,
                        terms::SpellCopyCount::Storm,
                        &context
                    ),
                    0
                );
            })
            .unwrap();
    }
}
