use bevy::prelude::{Component, Entity};

use crate::terms;

/// 607.2a: what a linked pair's exile recorded about the card it exiled.
///
/// `source` is the object whose ability exiled the card; `pair` is the pair that did it. The
/// record lives on the exiled object and dies with it when it leaves exile (400.7).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExileLink {
    pub source: Entity,
    pub pair: terms::LinkPair,
}
