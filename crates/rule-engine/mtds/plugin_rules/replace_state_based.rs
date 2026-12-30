use crate::sdk;

pub fn replace_state_based(rules: &mut sdk::PluginRules, id: &str, rule: sdk::StateBasedRule) {
    rules.changes.push(sdk::PluginChange::ReplaceStateBased {
        id: id.to_owned(),
        rule,
    });
}

#[cfg(test)]
mod tests {
    use crate::sdk::{
        GameView, Outcome, PlayerId, PluginChange, PluginRules, StateBasedRule, Waiting,
    };

    use super::replace_state_based;

    #[test]
    fn test_usage() {
        fn legend_rule(game: &GameView, player: PlayerId) -> Result<Outcome, Waiting> {
            let _ = game;
            Err(Waiting {
                player,
                count: 1,
                among: Vec::new(),
            })
        }
        let rule: StateBasedRule = legend_rule;
        let mut rules = PluginRules::default();
        replace_state_based(&mut rules, "704.5j", legend_rule);
        assert_eq!(
            rules.changes,
            vec![PluginChange::ReplaceStateBased {
                id: String::from("704.5j"),
                rule
            }]
        );
    }
}
