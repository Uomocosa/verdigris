use bevy::ecs::message::MessageCursor;
use bevy::prelude::{Entity, Resource};
use derive_more::{Deref, DerefMut};

use crate::cards;
use crate::players;
use crate::stack;
use vocabulary::logic;

#[derive(Resource, Debug, Clone, Default)]
pub struct ResolutionMayState {
    pub pending: Option<Entity>,
    pub chooser: Option<players::PlayerId>,
    pub decision: Option<bool>,
    pub agreed: bool,
    pub pending_effect: Option<logic::Effect>,
    pub choose_pending: Option<Entity>,
    pub choose_rest: Option<logic::Effect>,
    pub choose_outstanding: u32,
    pub sequence_pending: bool,
    pub resolutions_read: MessageCursor<stack::Resolution>,
}

#[derive(Resource, Debug, Clone, Copy, Default, Deref, DerefMut)]
pub struct ResolutionPayment(pub Option<(Entity, players::PlayerId, cards::Cost)>);

#[derive(Resource, Debug, Clone, Default, Deref, DerefMut)]
pub struct PendingFreeCasts(pub Vec<stack::PendingFreeCast>);

#[derive(Resource, Debug, Clone, Default, Deref, DerefMut)]
pub struct PendingHideaways(pub Vec<stack::PendingHideaway>);
