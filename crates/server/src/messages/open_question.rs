use atomic_delegate_macros::atomic_delegates;
use serde::{Deserialize, Serialize};
use verdigris_rule_engine::actions;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenQuestion {
    pub text: String,
    pub minimum: u32,
    pub maximum: u32,
    pub card: Option<u64>,
}

#[atomic_delegates]
impl OpenQuestion {
    #[must_use]
    pub fn from_choice(choice: &actions::Choice, card: Option<u64>) -> Self {}
}

impl OpenQuestion {
    #[must_use]
    pub(crate) fn count_words(count: actions::Count) -> String {
        if count.min == count.max {
            count.min.to_string()
        } else {
            format!("{} to {}", count.min, count.max)
        }
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::actions;

    use crate::OpenQuestion;

    #[test]
    fn test_usage() {
        let choice = actions::Choice::Number(actions::NumberChoice {
            player: verdigris_rule_engine::players::PlayerId(bevy::prelude::Entity::PLACEHOLDER),
            source: bevy::prelude::Entity::PLACEHOLDER,
            maximum: 4,
        });
        let question = OpenQuestion::from_choice(&choice, Some(7));
        assert_eq!(question.minimum, 0);
        assert_eq!(question.maximum, 4);
        assert_eq!(question.card, Some(7));
    }
}
