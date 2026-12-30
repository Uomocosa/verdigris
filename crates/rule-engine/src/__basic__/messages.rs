use std::marker::PhantomData;

use bevy::prelude::Message;
use derive_more::Deref;

use crate::players;
use crate::rules;
use magic_vocabulary::logic::event::Event;

#[derive(Message, Clone, Debug, Deref)]
pub struct Resolve<E>(pub E);

#[derive(Message, Clone, Debug, Deref)]
pub struct Did<E>(pub E);

#[derive(Message, Clone, Debug)]
pub struct May<E: Event> {
    pub event: E,
    pub then: rules::Then,
    pub chooser: players::PlayerId,
    pub applied: Vec<rules::ReplacementInstance>,
}

#[derive(Message, Clone, Copy, Debug, Deref, PartialEq, Eq)]
pub struct HooksDone<E>(pub PhantomData<E>);
