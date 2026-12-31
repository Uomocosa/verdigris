use verdigris_rule_engine::actions;

use crate::{MagicMatch, MatchError};

pub fn refusal(game: &MagicMatch, rejected: actions::Rejected) -> MatchError {
    let _ = game;
    MatchError::Refused(match rejected {
        actions::Rejected::CannotPay { .. } => "You cannot pay that cost yet".to_owned(),
        actions::Rejected::NoPriority { .. } => "You do not have priority".to_owned(),
        actions::Rejected::NothingToChoose { .. } => "There is nothing to choose".to_owned(),
        actions::Rejected::CannotCast { .. } | actions::Rejected::CannotPlay { .. } => {
            "That cannot be played now".to_owned()
        }
        actions::Rejected::CannotActivateManaAbility { .. } => {
            "That mana cannot be made now".to_owned()
        }
        actions::Rejected::CannotActivateAbility { .. } => {
            "That ability cannot be activated now".to_owned()
        }
        actions::Rejected::InvalidCombatDamage { .. } => {
            "That combat damage assignment is not legal".to_owned()
        }
        actions::Rejected::InvalidChoice { .. } => "That choice is not legal".to_owned(),
        other => format!("The game refused that move: {other:?}"),
    })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::actions;
    use verdigris_rule_engine::players::PlayerId;

    use crate::{GameFormat, MagicMatch};

    use super::refusal;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let error = refusal(
            &game,
            actions::Rejected::InvalidCombatDamage {
                player: PlayerId(Entity::PLACEHOLDER),
            },
        );
        assert_eq!(
            error.to_string(),
            "That combat damage assignment is not legal"
        );
    }
}
