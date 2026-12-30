use crate::sdk;

pub type Plugin = fn(&mut sdk::PluginRules);
