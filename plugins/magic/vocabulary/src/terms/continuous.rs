use crate::YOU;
use crate::card_text;
use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// A continuous effect with its filter, modification and duration.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Continuous {
    pub filter: logic::Filter,
    pub modification: terms::Modification,
    pub as_long_as: Option<logic::Condition>,
    /// 113.6b: the zone this ability functions in. `None` keeps the caller's default
    /// (battlefield for static changes, battlefield or stack for replacements).
    pub functions_in: Option<terms::ZoneName>,
    /// 607.1: the linked pair this ability belongs to, for a replacement that exiles. Numbered
    /// by `with_keyword_abilities`; `None` for an ability in no pair.
    pub pair: Option<terms::LinkPair>,
}

impl Continuous {
    /// A continuous effect on every object or player the filter matches, with no duration
    /// condition. Without a time word it is a static ability (611.3a-3b); with one
    /// (`until_end_of_turn()` and its kin) it is an effect of a resolving spell or
    /// ability whose set is fixed when it begins (611.2a, 611.2c).
    #[must_use]
    pub fn new(filter: impl Into<logic::Filter>, modification: terms::Modification) -> Self {
        Self {
            filter: filter.into(),
            modification,
            as_long_as: None,
            functions_in: None,
            pair: None,
        }
    }
}

impl Continuous {
    /// Stamps the instance of keyword `id` onto this continuous ability's condition and
    /// modification (702.157b).
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {
        if let Some(condition) = &mut self.as_long_as {
            condition.stamp_paid_instance(id, instance);
        }
        self.modification.stamp_instance(id, instance);
    }
}

#[rustfmt::skip]
impl Continuous {
    #[must_use]
    pub fn until_end_of_turn(self) -> logic::Effect { self.until(terms::Duration::UntilEndOfTurn) }

    #[must_use]
    pub fn until_end_of_combat(self) -> logic::Effect { self.until(terms::Duration::UntilEndOfCombat) }

    /// 611.2a: a continuous effect with no stated duration lasts until the end of the game.
    #[must_use]
    pub fn for_the_rest_of_the_game(self) -> logic::Effect { self.until(terms::Duration::UntilEndOfGame) }

    /// "During your turn" (702.161a): this ability holds only while its controller
    /// is the active player.
    #[must_use]
    pub fn during_your_turn(self) -> Self { self.as_long_as(card_text::active_player(YOU)) }
}

#[atomic_delegates]
impl Continuous {
    pub(crate) fn until(self, duration: terms::Duration) -> logic::Effect {}

    #[must_use]
    pub fn as_long_as(self, condition: logic::Condition) -> Self {}

    /// 113.6b: this ability functions only from `zone` (702.52a graveyard, 702.35a hand).
    #[must_use]
    pub fn functions_in(self, zone: impl Into<terms::ZoneName>) -> Self {}

    /// 607.2b: “when you do” — the triggered ability that functions when this
    /// replacement is applied. `it` is the object the replacement moved, the
    /// second ability functions in the zone the replacement moved it to, and
    /// the builder adds the `this_way()` condition itself: only a card moved
    /// this way triggers, not one another effect put there. Returns the
    /// replacement and its linked trigger (702.35a madness).
    #[must_use]
    pub fn when_you_do(
        self,
        follow_up: impl FnOnce(terms::ArgRef) -> logic::Effect,
    ) -> Vec<terms::Modification> {
    }
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::card_text;
    use crate::creature;
    use crate::keywords::flying;

    #[test]
    fn test_usage() {
        let ability = card_text::all(creature()).gain(flying()).during_your_turn();
        assert_eq!(
            ability.as_long_as,
            Some(card_text::active_player(YOU)),
            "702.161a: during your turn"
        );
    }
}
