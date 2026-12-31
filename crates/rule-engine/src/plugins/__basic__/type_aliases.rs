use crate::Resolve;
use crate::cards;
use crate::plugins;

pub type Plugin = fn(&mut plugins::PluginRules);

pub type CarriedOutcome = (
    magic_vocabulary::logic::Outcome,
    Vec<plugins::PendingQuestion>,
);

pub type LifeLosses<'w, 's> =
    bevy::prelude::MessageReader<'w, 's, Resolve<magic_vocabulary::events::LoseLife>>;
pub type LifeGains<'w, 's> =
    bevy::prelude::MessageReader<'w, 's, Resolve<magic_vocabulary::events::GainLife>>;

pub type BattlefieldPermanents<'w, 's> = bevy::prelude::Query<
    'w,
    's,
    (
        bevy::prelude::Entity,
        &'static cards::Controller,
        &'static cards::Owner,
        Option<&'static cards::FaceDown>,
        Option<&'static cards::WorldSince>,
    ),
    bevy::prelude::With<cards::OnBattlefield>,
>;
