use crate::CAST;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

/// The players named relatively by card text: you, opponents, or all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Players {
    You,
    Opponents,
    All,
    /// The opponents other than one named player (702.116a: “for each opponent other than
    /// defending player”). Resolving it needs the named player, so only a resolver that
    /// can resolve references (an effect context) excludes them; `resolve` alone falls
    /// back to all opponents.
    OtherThan(terms::ArgRef),
}

#[rustfmt::skip]
impl From<logic::You> for Players {
    fn from(_: logic::You) -> Self { Self::You }
}

#[rustfmt::skip]
impl std::ops::BitOr<logic::Filter> for Players {
    type Output = logic::Filter;
    fn bitor(self, rhs: logic::Filter) -> logic::Filter { logic::Filter::from(self) | rhs }
}

#[rustfmt::skip]
impl std::ops::BitAnd<logic::Filter> for Players {
    type Output = logic::Filter;
    fn bitand(self, rhs: logic::Filter) -> logic::Filter { logic::Filter::from(self) & rhs }
}

#[rustfmt::skip]
impl std::ops::BitAnd<logic::Condition> for Players {
    type Output = logic::Filter;
    fn bitand(self, rhs: logic::Condition) -> logic::Filter { logic::Filter::from(self) & rhs }
}

#[rustfmt::skip]
impl std::ops::BitAnd<terms::HappenedWithin> for Players {
    type Output = logic::Filter;
    fn bitand(self, rhs: terms::HappenedWithin) -> logic::Filter { logic::Filter::from(self) & logic::Condition::from(rhs) }
}

#[rustfmt::skip]
impl Players {
    /// "Whenever [players] cast [a spell]": the spell, controlled by them, becomes cast (601.2a, 601.2i).
    #[must_use]
    pub fn cast(self, spell: logic::Filter) -> card_text::abilities::typed_trigger::TypedTrigger<events::Cast> {
        (spell & card_text::controlled_by(self)).provided(CAST)
    }

    /// "Whenever [one of these players] [definition]": `OPPONENT.provided(LOSE_LIFE)`.
    #[must_use]
    pub fn provided<E: logic::RoleSet>(
        self,
        definition: logic::Definition<E>,
    ) -> card_text::abilities::typed_trigger::TypedTrigger<E> {
        logic::Filter::from(self).provided(definition)
    }
}

impl Players {
    /// “[These players] other than [that player]” (702.116a): the opponents except the
    /// named one. Made on `OPPONENT`: `OPPONENT.other_than(DEFENDING_PLAYER)`.
    #[must_use]
    pub fn other_than(self, excluded: impl Into<terms::ArgRef>) -> Self {
        match self {
            Self::Opponents => Self::OtherThan(excluded.into()),
            _ => self,
        }
    }

    /// # Notes
    ///
    /// 102.3: “In a multiplayer game between teams, a player’s teammates are the other
    /// players on their team, and the player’s opponents are all players not on their
    /// team.” This counts everyone but you as an opponent, which is wrong for teams.
    #[must_use]
    pub fn resolve(
        self,
        you: Option<terms::PlayerId>,
        in_game: &[terms::PlayerId],
    ) -> Vec<terms::PlayerId> {
        match (self, you) {
            (Self::You, Some(player)) => vec![player],
            (Self::Opponents | Self::OtherThan(_), Some(player)) => {
                in_game.iter().copied().filter(|candidate| *candidate != player).collect()
            }
            (Self::You | Self::Opponents | Self::OtherThan(_), None) => Vec::new(),
            (Self::All, _) => in_game.to_vec(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Players;

    #[test]
    fn test_usage() {
        let first = terms::PlayerId(Entity::from_raw_u32(1).unwrap());
        let second = terms::PlayerId(Entity::from_raw_u32(2).unwrap());
        let in_game = vec![first, second];
        assert_eq!(Players::You.resolve(Some(first), &in_game), vec![first]);
        assert_eq!(
            Players::Opponents.resolve(Some(first), &in_game),
            vec![second]
        );
        assert_eq!(Players::All.resolve(Some(first), &in_game), in_game);
        assert_eq!(
            Players::Opponents
                .other_than(terms::ArgRef::Entity(*second))
                .resolve(Some(first), &in_game),
            vec![second],
            "without a resolver for the excluded player, other_than falls back to all opponents"
        );
        assert_eq!(Players::You.resolve(None, &in_game), Vec::new());
        assert_eq!(Players::Opponents.resolve(None, &in_game), Vec::new());
    }
}
