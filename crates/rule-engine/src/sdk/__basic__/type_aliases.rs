use crate::Resolve;
use crate::sdk;

pub type Plugin = fn(&mut sdk::PluginRules);

pub type CarriedOutcome = (magic_vocabulary::logic::Outcome, Vec<sdk::PendingQuestion>);

pub type LifeLosses<'w, 's> =
    bevy::prelude::MessageReader<'w, 's, Resolve<magic_vocabulary::events::LoseLife>>;
pub type LifeGains<'w, 's> =
    bevy::prelude::MessageReader<'w, 's, Resolve<magic_vocabulary::events::GainLife>>;
