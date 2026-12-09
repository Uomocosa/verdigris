use bevy::prelude::Entity;

use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::events;
use crate::history;
use vocabulary::terms;

pub fn has_activated(
    history: &history::GameHistory,
    permanent: Entity,
    ability: terms::AbilityIndex,
    limit: terms::ActivationLimit,
    current_turn: u32,
) -> bool {
    let is_this_permanent = |row: &history::HappenedRow| {
        row.event == *events::Activate::ID
            && row.arg == *events::Activate::PERMANENT
            && row.value == Value::Entity(permanent.to_bits())
    };
    let is_this_ability = |row: &history::HappenedRow| {
        row.arg == *events::Activate::ABILITY && row.value == Value::Int(i64::from(*ability))
    };
    match limit {
        terms::ActivationLimit::Unlimited => false,
        terms::ActivationLimit::OnceEachTurn | terms::ActivationLimit::Once => {
            history.happened_rows.iter().filter(|row| is_this_permanent(row)).any(|activation| {
                let in_window =
                    limit == terms::ActivationLimit::Once || activation.turn == current_turn;
                in_window
                    && history
                        .happened_rows
                        .iter()
                        .any(|row| row.seq == activation.seq && is_this_ability(row))
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events;
    use crate::history;
    use crate::rules;
    use vocabulary::logic::event::Event;
    use vocabulary::terms::AbilityIndex;
    use vocabulary::terms::ActivationLimit;

    use super::has_activated;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let mut history = history::GameHistory::default();
        history.record(
            1,
            events::Activate::ID,
            &[
                (
                    events::Activate::PERMANENT,
                    rules::ArgValue::Entity(permanent),
                ),
                (events::Activate::ABILITY, rules::ArgValue::Amount(2)),
            ],
        );

        assert!(has_activated(
            &history,
            permanent,
            AbilityIndex(2),
            ActivationLimit::Once,
            2
        ));
        assert!(has_activated(
            &history,
            permanent,
            AbilityIndex(2),
            ActivationLimit::OnceEachTurn,
            1
        ));
        assert!(!has_activated(
            &history,
            permanent,
            AbilityIndex(2),
            ActivationLimit::OnceEachTurn,
            2
        ));
    }
}
