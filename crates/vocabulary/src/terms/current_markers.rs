use crate::logic;
use crate::terms;
use bevy::ecs::query::{Has, QueryData};

/// The derived components currently held by an object on the battlefield.
#[derive(QueryData)]
#[query_data(derive(Clone, Copy))]
pub struct CurrentMarkers<'a> {
    pub on_battlefield: Has<terms::OnBattlefield>,
    pub effective: Option<&'a terms::EffectivePT>,
    pub colors: Option<&'a logic::EffectiveColors>,
    pub subtypes: Option<&'a logic::EffectiveSubtypes>,
    pub at_step: Option<&'a terms::TriggeredAtStep>,
    pub creature: Has<terms::Creature>,
    pub phased_out: Has<terms::PhasedOut>,
}
