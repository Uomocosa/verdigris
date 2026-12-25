use bevy::prelude::{Entity, Resource};
use derive_more::{Deref, DerefMut};

use crate::cards;
use crate::players;
use crate::stack;

#[derive(Resource, Debug, Clone, Copy, Default, Deref, DerefMut)]
pub struct ResolutionPayment(pub Option<(Entity, players::PlayerId, cards::Cost)>);

#[derive(Resource, Debug, Clone, Default, Deref, DerefMut)]
pub struct PendingFreeCasts(pub Vec<stack::PendingFreeCast>);

#[derive(Resource, Debug, Clone, Default, Deref, DerefMut)]
pub struct PendingExilesFromTop(pub Vec<stack::PendingExileFromTop>);

#[derive(Resource, Debug, Clone, Default, Deref, DerefMut)]
pub struct PendingRevealsFromTop(pub Vec<stack::PendingRevealTop>);
