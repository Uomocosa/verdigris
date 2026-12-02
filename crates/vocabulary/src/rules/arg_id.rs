use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Component;
use derive_more::Deref;

use crate::cards;
use crate::keywords;
use crate::rules;
use crate::rules::traits::entity_component::EntityComponent;
use crate::zones;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct ArgId(pub &'static str);

#[rustfmt::skip]
impl ArgId {
    #[must_use]
    pub const fn controller(self) -> rules::ArgRef { rules::ArgRef::ControllerOf(self) }

    #[must_use]
    pub const fn owner(self) -> rules::ArgRef { rules::ArgRef::OwnerOf(self) }

    #[must_use]
    pub fn has(self, keyword: impl Into<keywords::KeywordId>) -> rules::Condition {
        rules::has_keyword(keyword.into()).of(self)
    }

    #[must_use]
    pub fn exile(self) -> rules::EventTemplate {
        rules::EventTemplate::Exile { what: self.into() }
    }

    #[must_use]
    pub fn is<C: Component>(self) -> rules::Condition {
        rules::has::<C>().of(self)
    }

    #[must_use]
    pub fn is_a(self, card_type: cards::CardType) -> rules::Condition {
        rules::card_type(card_type).of(self)
    }

    #[must_use]
    pub fn is_in(self, zone: zones::Zone, owner: impl Into<rules::ArgRef>) -> rules::Condition {
        rules::in_zone(zone, owner).of(self)
    }

    #[must_use]
    pub fn is_owned_by(self, owner: impl Into<rules::ArgRef>) -> rules::Condition {
        rules::points_to::<cards::Owner>(owner).of(self)
    }

    #[must_use]
    pub fn is_controlled_by(self, controller: impl Into<rules::ArgRef>) -> rules::Condition {
        rules::points_to::<cards::Controller>(controller).of(self)
    }

    #[must_use]
    pub fn points_to<C: EntityComponent>(self, target: impl Into<rules::ArgRef>) -> rules::Condition {
        rules::points_to::<C>(target).of(self)
    }

    #[must_use]
    pub fn has_priority(self) -> rules::Condition { rules::has_priority(self) }

    #[must_use]
    pub fn is_active(self) -> rules::Condition { rules::active_player(self) }

    #[must_use]
    pub fn can_play_a_land(self) -> rules::Condition { rules::land_play_available(self) }

    #[must_use]
    pub const fn is_amount(self, comparison: rules::Comparison) -> rules::Condition {
        rules::Condition::ArgAmount(self, comparison)
    }
}

#[atomic_delegates]
impl ArgId {
    #[must_use]
    pub fn lose_life(self, amount: impl Into<rules::Amount>) -> rules::EventTemplate {}
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::keywords;
    use crate::rules;
    use crate::zones;

    use super::ArgId;

    #[test]
    fn test_usage() {
        let id = ArgId("spell_or_ability");
        assert_eq!(id.controller(), rules::ArgRef::ControllerOf(id));
        assert_eq!(id.owner(), rules::ArgRef::OwnerOf(id));
        assert_eq!(
            id.has(keywords::Keyword::from_plain(
                keywords::KeywordId("702.9/flying"),
                Vec::new,
            )),
            rules::has_keyword(keywords::KeywordId("702.9/flying")).of(id)
        );
        assert_eq!(id.exile(), rules::EventTemplate::Exile { what: id.into() });
        assert_eq!(
            id.is::<cards::Creature>(),
            rules::has::<cards::Creature>().of(id)
        );
        assert_eq!(
            id.has(keywords::KeywordId("702.9/flying")),
            rules::has_keyword(keywords::KeywordId("702.9/flying")).of(id)
        );
        assert_eq!(
            id.is_amount(rules::Value(2).or_more()),
            rules::Condition::ArgAmount(id, rules::Comparison::OrMore(2)),
        );
    }

    #[test]
    fn builders_name_the_condition_on_the_argument() {
        let card = ArgId("card");
        let player = ArgId("player");
        assert_eq!(
            card.is_a(cards::CardType::Land),
            rules::card_type(cards::CardType::Land).of(card)
        );
        assert_eq!(
            card.is_in(zones::Zone::Hand, player),
            rules::in_zone(zones::Zone::Hand, player).of(card)
        );
        assert_eq!(
            card.is_owned_by(player),
            rules::points_to::<cards::Owner>(player).of(card)
        );
        assert_eq!(
            card.is_controlled_by(player),
            rules::points_to::<cards::Controller>(player).of(card)
        );
        assert_eq!(
            card.points_to::<cards::Blocking>(player),
            rules::points_to::<cards::Blocking>(player).of(card)
        );
        assert_eq!(player.has_priority(), rules::has_priority(player));
        assert_eq!(player.is_active(), rules::active_player(player));
        assert_eq!(player.can_play_a_land(), rules::land_play_available(player));
    }
}
