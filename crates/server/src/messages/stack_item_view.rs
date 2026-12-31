use serde::{Deserialize, Serialize};

use crate::{StackSnapshot, StackTarget, StackTargetView};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackItemView {
    pub id: u64,
    pub name: Option<String>,
    pub controller_seat: u32,
    pub card: Option<u64>,
    pub targets: Vec<StackTargetView>,
}

impl From<&StackSnapshot> for StackItemView {
    fn from(item: &StackSnapshot) -> Self {
        Self {
            id: item.entity.to_bits(),
            name: item.name.clone(),
            controller_seat: item.controller_seat,
            card: item.card.map(bevy::prelude::Entity::to_bits),
            targets: item
                .targets
                .iter()
                .map(|target| match target {
                    StackTarget::Card(card) => StackTargetView::Card(card.to_bits()),
                    StackTarget::Player(seat) => StackTargetView::Player(*seat),
                })
                .collect(),
        }
    }
}
