use bevy::prelude::Entity;

use crate::actions;
use crate::testing;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlayError {
    #[error("step {index} ({step:?}) was rejected: {rejection:?}")]
    Rejected {
        index: usize,
        step: testing::PlayStep,
        rejection: actions::Rejected,
    },
    #[error("card {card:?} has {count} abilities; use mana_ability(color) to pick one")]
    AmbiguousAbility {
        index: usize,
        card: Entity,
        count: usize,
    },
    #[error("datalog legality disagrees with the engine:\n{0}")]
    OracleDisagreement(String),
    #[error("game stalled: too many passes without progress")]
    Stalled,
}

impl From<testing::TestError> for PlayError {
    fn from(error: testing::TestError) -> Self {
        match error {
            testing::TestError::ActionNotSent(disagreement) => {
                Self::OracleDisagreement(disagreement)
            }
            testing::TestError::Play(error) => error,
            testing::TestError::Cards(error) => Self::OracleDisagreement(error.to_string()),
            testing::TestError::Expect(error) => Self::OracleDisagreement(error.to_string()),
        }
    }
}

impl PlayError {
    #[must_use]
    pub const fn rejection(&self) -> Option<&actions::Rejected> {
        match self {
            Self::Rejected { rejection, .. } => Some(rejection),
            Self::AmbiguousAbility { .. } | Self::Stalled | Self::OracleDisagreement(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PlayError;

    #[test]
    fn test_usage() {
        assert!(PlayError::Stalled.rejection().is_none());
        assert!(
            PlayError::AmbiguousAbility {
                index: 0,
                card: bevy::prelude::Entity::PLACEHOLDER,
                count: 2,
            }
            .rejection()
            .is_none()
        );
    }
}
