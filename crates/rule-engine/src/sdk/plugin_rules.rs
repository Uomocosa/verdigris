use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::sdk;

#[derive(Debug, Clone, PartialEq, Eq, Default, Deref)]
pub struct PluginRules {
    pub changes: Vec<sdk::PluginChange>,
}

#[atomic_delegates]
impl PluginRules {
    pub fn replace(&mut self, id: &str, rule: sdk::EventRule) {}

    pub fn replace_state_based(&mut self, id: &str, rule: sdk::StateBasedRule) {}
}

#[rustfmt::skip]
impl PluginRules {
    pub fn remove(&mut self, id: &str) { self.changes.push(sdk::PluginChange::Remove { id: id.to_owned() }); }
}

#[cfg(test)]
mod tests {
    use crate::sdk::{EventRule, Events, GameView, Outcome, PluginChange, PluginRules};

    #[test]
    fn test_usage() {
        fn mill_rule(_game: &GameView, _events: &Events) -> Outcome {
            Outcome::nothing()
        }
        let rule: EventRule = mill_rule;
        let mut rules = PluginRules::default();
        rules.replace("701.17a", mill_rule);
        rules.remove("704.5j");
        assert_eq!(
            rules.changes,
            vec![
                PluginChange::ReplaceEvents {
                    id: String::from("701.17a"),
                    rule
                },
                PluginChange::Remove {
                    id: String::from("704.5j")
                },
            ]
        );
        assert_eq!(PluginRules::default().changes.len(), 0);
    }
}
