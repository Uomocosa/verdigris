use crate::sdk;

pub fn replace(rules: &mut sdk::PluginRules, id: &str, rule: sdk::EventRule) {
    rules.changes.push(sdk::PluginChange::ReplaceEvents {
        id: id.to_owned(),
        rule,
    });
}

#[cfg(test)]
mod tests {
    use crate::sdk::{EventRule, Events, GameView, Outcome, PluginChange, PluginRules};

    use super::replace;

    #[test]
    fn test_usage() {
        fn mill_rule(_game: &GameView, _events: &Events) -> Outcome {
            Outcome::nothing()
        }
        let rule: EventRule = mill_rule;
        let mut rules = PluginRules::default();
        replace(&mut rules, "701.17a", mill_rule);
        assert_eq!(
            rules.changes,
            vec![PluginChange::ReplaceEvents {
                id: String::from("701.17a"),
                rule
            }]
        );
    }
}
