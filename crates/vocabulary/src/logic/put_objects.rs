use bevy::prelude::Entity;

use crate::logic;
use crate::terms;

/// The objects a rule's `put` moves.
///
/// Named cards, or the top cards of a zone it names itself
/// (`put(top(n).of(zone)).into(..)`, 701.17a). A card's `put` never reaches this type;
/// it builds a [`logic::PutEffect`] instead.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PutObjects {
    /// `put(vec![entity])`: these cards, now.
    Cards(
        #[serde(
            serialize_with = "crate::terms::serialize_entities::serialize_entities",
            deserialize_with = "crate::terms::deserialize_entities::deserialize_entities"
        )]
        Vec<Entity>,
    ),
    /// `put(top(count).of(zone))`: the first `count` cards of `zone`, read when the
    /// outcome is carried out.
    TopOf { zone: terms::Zone, count: u32 },
}

impl From<Vec<Entity>> for PutObjects {
    fn from(cards: Vec<Entity>) -> Self {
        Self::Cards(cards)
    }
}

impl From<logic::All> for PutObjects {
    fn from(all: logic::All) -> Self {
        Self::Cards(all.cards.into_iter().map(|card| card.entity).collect())
    }
}

#[rustfmt::skip]
impl logic::PutArg for logic::All {
    type Builder = logic::Put;

    fn into_put(self) -> Self::Builder {
        logic::Put(self.into())
    }
}

#[rustfmt::skip]
impl logic::PutArg for Vec<Entity> {
    type Builder = logic::Put;

    fn into_put(self) -> Self::Builder {
        logic::Put(self.into())
    }
}

#[rustfmt::skip]
impl logic::PutArg for PutObjects {
    type Builder = logic::Put;

    fn into_put(self) -> Self::Builder {
        logic::Put(self)
    }
}

// no test_usage necessary
