use bevy::prelude::Entity;

use crate::sdk;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PutObjects {
    Cards(Vec<Entity>),
    TopOf { zone: sdk::ZoneDest, count: u32 },
}

impl From<Vec<Entity>> for PutObjects {
    fn from(cards: Vec<Entity>) -> Self {
        Self::Cards(cards)
    }
}
