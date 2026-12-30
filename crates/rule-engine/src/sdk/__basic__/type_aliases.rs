use crate::sdk;

pub type EventRule = fn(&sdk::GameView, &sdk::Events) -> sdk::Outcome;

pub type StateBasedRule = fn(&sdk::GameView, sdk::PlayerId) -> Result<sdk::Outcome, sdk::Waiting>;

pub type Plugin = fn(&mut sdk::PluginRules);
