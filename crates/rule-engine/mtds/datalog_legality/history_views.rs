use std::collections::BTreeMap;

use frogmyr::Facts;
use frogmyr::Rel;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::legality;

pub fn history_views(
    grouped: &BTreeMap<(u32, u32, &str), BTreeMap<&str, Value>>,
    facts: &mut Facts,
) {
    let views: [(&str, Rel, &[&str]); 5] = [
        (
            *events::Activate::ID,
            legality::DatalogLegality::DID_ACTIVATE,
            &[
                *events::Activate::PERMANENT,
                *events::Activate::PLAYER,
                *events::Activate::ABILITY,
            ],
        ),
        (
            *events::Cast::ID,
            legality::DatalogLegality::DID_CAST,
            &[*events::Cast::SPELL, *events::Cast::CASTER],
        ),
        (
            *events::Play::ID,
            legality::DatalogLegality::DID_PLAY,
            &[*events::Play::CARD, *events::Play::PLAYER],
        ),
        (
            *events::Attack::ID,
            legality::DatalogLegality::DID_ATTACK,
            &[*events::Attack::ATTACKER],
        ),
        (
            *events::DeclareBlocker::ID,
            legality::DatalogLegality::DID_DECLARE_BLOCKER,
            &[
                *events::DeclareBlocker::BLOCKER,
                *events::DeclareBlocker::ATTACKER,
            ],
        ),
    ];
    for ((turn, seq, event), argued) in grouped {
        for (id, rel, arg_names) in views {
            if *event != id {
                continue;
            }
            let mut values = vec![Value::Int(i64::from(*turn)), Value::Int(i64::from(*seq))];
            for arg in arg_names {
                let Some(value) = argued.get(arg) else {
                    break;
                };
                values.push(*value);
            }
            if values.len() == arg_names.len().saturating_add(2) {
                let _ = facts.add(rel, values);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use frogmyr::Facts;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::events;
    use crate::legality;

    use super::history_views;

    #[test]
    fn test_usage() {
        let mut grouped: BTreeMap<(u32, u32, &str), BTreeMap<&str, Value>> = BTreeMap::new();
        grouped
            .entry((1, 0, *events::Attack::ID))
            .or_default()
            .insert(*events::Attack::ATTACKER, Value::Entity(7));
        let mut facts = Facts::default();
        history_views(&grouped, &mut facts);
        assert!(facts.contains(
            &legality::DatalogLegality::DID_ATTACK,
            &[Value::Int(1), Value::Int(0), Value::Entity(7)],
        ));
    }
}
