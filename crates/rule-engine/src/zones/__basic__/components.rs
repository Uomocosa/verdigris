use bevy::prelude::Component;
use derive_more::Deref;

use crate::cards;
use crate::counters;

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct LastKnown {
    #[deref]
    pub characteristics: cards::Characteristics,
    pub counters: counters::Counters,
}
