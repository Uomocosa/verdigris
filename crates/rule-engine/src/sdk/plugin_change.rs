use crate::sdk;

#[derive(Debug, Clone)]
pub enum PluginChange {
    ReplaceEvents {
        id: String,
        rule: sdk::EventRule,
    },
    ReplaceStateBased {
        id: String,
        rule: sdk::StateBasedRule,
    },
    Remove {
        id: String,
    },
}

impl PartialEq for PluginChange {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::ReplaceEvents { id, .. }, Self::ReplaceEvents { id: other_id, .. })
            | (Self::ReplaceStateBased { id, .. }, Self::ReplaceStateBased { id: other_id, .. })
            | (Self::Remove { id }, Self::Remove { id: other_id }) => id == other_id,
            _ => false,
        }
    }
}

impl Eq for PluginChange {}

#[cfg(test)]
mod tests {
    use crate::sdk::{Events, GameView, Outcome, PluginChange};

    #[test]
    fn test_usage() {
        fn mill_rule(_game: &GameView, _events: &Events) -> Outcome {
            Outcome::nothing()
        }
        fn other_rule(_game: &GameView, _events: &Events) -> Outcome {
            Outcome::nothing()
        }
        let first = PluginChange::ReplaceEvents {
            id: String::from("701.17a"),
            rule: mill_rule,
        };
        let same_id = PluginChange::ReplaceEvents {
            id: String::from("701.17a"),
            rule: other_rule,
        };
        let removed = PluginChange::Remove {
            id: String::from("701.17a"),
        };
        assert_eq!(first, same_id);
        assert_ne!(first, removed);
    }
}
