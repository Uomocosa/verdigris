use crate::sdk;

pub type Plugin = fn(&mut sdk::PluginRules);

pub type CarriedOutcome = (magic_vocabulary::logic::Outcome, Vec<sdk::PendingQuestion>);
