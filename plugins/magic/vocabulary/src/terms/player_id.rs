use bevy::prelude::Entity;
use derive_more::Deref;

use crate::logic;
use crate::terms;

/// The entity that stands for a player in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deref)]
pub struct PlayerId(pub Entity);

#[rustfmt::skip]
impl serde::Serialize for PlayerId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_u64(self.to_bits())
    }
}

impl<'de> serde::Deserialize<'de> for PlayerId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let bits = <u64 as serde::Deserialize>::deserialize(deserializer)?;
        if terms::deserialize_entity::real_entity_refused(bits) {
            terms::deserialize_entity::note_real_entity_refused(bits);
            return Err(serde::de::Error::custom(format!(
                "card data named a real player entity ({bits}); real entities are refused while reading plugin cards"
            )));
        }
        let entity = Entity::try_from_bits(bits)
            .ok_or_else(|| serde::de::Error::custom("invalid player entity"))?;
        Ok(Self(entity))
    }
}

#[rustfmt::skip]
impl PlayerId {
    /// This player's life total, as a number a rule can change (119.3).
    #[must_use]
    pub const fn life(self) -> logic::PlayerLife { logic::PlayerLife { player: self } }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::{Action, PlayerLife};

    use super::PlayerId;

    #[test]
    fn test_usage() {
        let player = PlayerId(Entity::PLACEHOLDER);
        assert_eq!(player.life(), PlayerLife { player });
        assert_eq!(
            player.life().decrease(1).actions,
            vec![Action::ChangeNumber {
                subject: *player,
                number: crate::terms::ComponentId("life"),
                delta: -1,
            }]
        );
    }
}
