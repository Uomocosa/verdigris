use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::Entity;

use crate::actions;
use crate::effects;
use crate::events;
use crate::rules;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChoiceWhy {
    Duplicate,
    NotAllowed(Entity),
    TooFew { min: u32 },
    TooMany { max: u32 },
    MustOrderAll,
    IllegalMode(usize),
    TotalPowerTooLow { at_least: u32, total: i32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Candidates {
    Fixed(BTreeSet<Entity>),
    Checked {
        candidates: BTreeSet<Entity>,
        check: actions::CandidateCheck,
    },
    Matching {
        filter: effects::Filter,
        context: events::AbilityContext,
        check: actions::CandidateCheck,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CandidateCheck {
    None,
    BecomeTarget,
    Discard {
        cause: rules::EventId,
        spell: Entity,
    },
    Exchange {
        cause: rules::EventId,
        object: Entity,
    },
    Sacrifice {
        cause: rules::EventId,
    },
    Choose {
        cause: rules::EventId,
        then: Option<Box<vocabulary::logic::Effect>>,
        filter: Box<vocabulary::logic::Filter>,
        spell: Entity,
        zones: Box<BTreeMap<Entity, Entity>>,
        pair: Option<vocabulary::terms::LinkPair>,
    },
    Search(Box<actions::SearchCheck>),
    Look(Box<actions::LookCheck>),
    TotalPower {
        at_least: u32,
    },
}
