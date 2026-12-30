use crate::terms;
use bevy::prelude::Entity;
use derive_more::From;

/// One value carried in an event's argument list.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, serde::Serialize, serde::Deserialize)]
pub enum ArgValue {
    Entity(
        #[serde(
            serialize_with = "crate::terms::serialize_entity::serialize_entity",
            deserialize_with = "crate::terms::deserialize_entity::deserialize_entity"
        )]
        Entity,
    ),
    Entities(
        #[serde(
            serialize_with = "crate::terms::serialize_entities::serialize_entities",
            deserialize_with = "crate::terms::deserialize_entities::deserialize_entities"
        )]
        Vec<Entity>,
    ),
    Player(terms::PlayerId),
    ObjectOrPlayer(terms::ObjectOrPlayer),
    Amount(u32),
    Event(terms::EventId),
    Counter(terms::CounterId),
}

#[rustfmt::skip]
impl From<terms::CardId> for ArgValue {
    fn from(card: terms::CardId) -> Self { Self::Entity(*card) }
}

impl ArgValue {
    #[must_use]
    pub fn entity(&self) -> Option<Entity> {
        match self {
            Self::Entity(entity) => Some(*entity),
            Self::ObjectOrPlayer(found) => Some(found.entity()),
            _ => None,
        }
    }

    #[must_use]
    pub fn entities(&self) -> Option<Vec<Entity>> {
        match self {
            Self::Entities(entities) => Some(entities.clone()),
            _ => None,
        }
    }

    #[must_use]
    pub const fn player(&self) -> Option<terms::PlayerId> {
        match self {
            Self::Player(player) => Some(*player),
            _ => None,
        }
    }

    #[must_use]
    pub const fn object_or_player(&self) -> Option<terms::ObjectOrPlayer> {
        match self {
            Self::ObjectOrPlayer(found) => Some(*found),
            _ => None,
        }
    }

    #[must_use]
    pub const fn amount(&self) -> Option<u32> {
        match self {
            Self::Amount(amount) => Some(*amount),
            _ => None,
        }
    }

    #[must_use]
    pub const fn event(&self) -> Option<terms::EventId> {
        match self {
            Self::Event(event) => Some(*event),
            _ => None,
        }
    }

    #[must_use]
    pub const fn counter(&self) -> Option<terms::CounterId> {
        match self {
            Self::Counter(counter) => Some(*counter),
            _ => None,
        }
    }

    #[must_use]
    pub const fn kind(&self) -> terms::ArgKind {
        match self {
            Self::Entity(_) => terms::ArgKind::Entity,
            Self::Entities(_) => terms::ArgKind::Entities,
            Self::Player(_) => terms::ArgKind::Player,
            Self::ObjectOrPlayer(_) => terms::ArgKind::ObjectOrPlayer,
            Self::Amount(_) => terms::ArgKind::Amount,
            Self::Event(_) => terms::ArgKind::Event,
            Self::Counter(_) => terms::ArgKind::Counter,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::logic::arg_value::ArgValue;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let entity = Entity::PLACEHOLDER;
        let player = terms::PlayerId(Entity::from_raw_u32(1).unwrap());
        let event = terms::EventId("601.2a/cast");
        let counter = terms::CounterId("122.1/time");
        assert_eq!(ArgValue::Entity(entity).entity(), Some(entity));
        assert_eq!(ArgValue::Entity(entity).kind(), terms::ArgKind::Entity);
        assert_eq!(
            ArgValue::Entities(vec![entity]).entities(),
            Some(vec![entity])
        );
        assert_eq!(
            ArgValue::Entities(vec![entity]).kind(),
            terms::ArgKind::Entities
        );
        assert_eq!(ArgValue::Player(player).player(), Some(player));
        assert_eq!(ArgValue::Player(player).kind(), terms::ArgKind::Player);
        assert_eq!(
            ArgValue::ObjectOrPlayer(terms::ObjectOrPlayer::Object(entity)).object_or_player(),
            Some(terms::ObjectOrPlayer::Object(entity))
        );
        assert_eq!(
            ArgValue::ObjectOrPlayer(terms::ObjectOrPlayer::Object(entity)).entity(),
            Some(entity)
        );
        assert_eq!(
            ArgValue::ObjectOrPlayer(terms::ObjectOrPlayer::Object(entity)).kind(),
            terms::ArgKind::ObjectOrPlayer
        );
        assert_eq!(
            ArgValue::ObjectOrPlayer(terms::ObjectOrPlayer::Player(player)).entity(),
            Some(*player)
        );
        assert_eq!(
            ArgValue::ObjectOrPlayer(terms::ObjectOrPlayer::Player(player)).player(),
            None
        );
        assert_eq!(ArgValue::Amount(3).amount(), Some(3));
        assert_eq!(ArgValue::Amount(3).kind(), terms::ArgKind::Amount);
        assert_eq!(ArgValue::Event(event).event(), Some(event));
        assert_eq!(ArgValue::Event(event).kind(), terms::ArgKind::Event);
        assert_eq!(ArgValue::Counter(counter).counter(), Some(counter));
        assert_eq!(ArgValue::Counter(counter).kind(), terms::ArgKind::Counter);
        assert_eq!(ArgValue::Entity(entity).player(), None);
        assert_eq!(ArgValue::Amount(3).entity(), None);
    }
}
