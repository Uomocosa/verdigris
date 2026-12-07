use crate::card_text;
use crate::logic;
use crate::logic::entity_component::EntityComponent;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Component;
use derive_more::Deref;

/// The name of one slot in an event's argument list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct ArgId(pub &'static str);

#[rustfmt::skip]
impl ArgId {
    #[must_use]
    pub const fn controller(self) -> terms::ArgRef { terms::ArgRef::ControllerOf(self) }

    #[must_use]
    pub const fn owner(self) -> terms::ArgRef { terms::ArgRef::OwnerOf(self) }

    #[must_use]
    pub fn has(self, keyword: impl Into<terms::KeywordId>) -> logic::Condition {
        card_text::has_keyword(keyword.into()).of(self)
    }

    #[must_use]
    pub fn is<C: Component>(self) -> logic::Condition {
        card_text::has::<C>().of(self)
    }

    #[must_use]
    pub fn is_a(self, card_type: terms::CardType) -> logic::Condition {
        card_text::card_type(card_type).of(self)
    }

    #[must_use]
    pub fn is_in(self, zone: terms::Zone) -> logic::Condition {
        card_text::in_zone(zone).of(self)
    }

    #[must_use]
    pub fn is_owned_by(self, owner: impl Into<terms::ArgRef>) -> logic::Condition {
        card_text::points_to::<terms::Owner>(owner).of(self)
    }

    #[must_use]
    pub fn is_controlled_by(self, controller: impl Into<terms::ArgRef>) -> logic::Condition {
        card_text::points_to::<terms::Controller>(controller).of(self)
    }

    #[must_use]
    pub fn points_to<C: EntityComponent>(self, target: impl Into<terms::ArgRef>) -> logic::Condition {
        card_text::points_to::<C>(target).of(self)
    }

    #[must_use]
    pub fn has_priority(self) -> logic::Condition { card_text::has_priority(self) }

    #[must_use]
    pub fn is_active(self) -> logic::Condition { card_text::active_player(self) }

    #[must_use]
    pub fn can_play_a_land(self) -> logic::Condition { card_text::land_play_available(self) }

    #[must_use]
    pub const fn is_amount(self, comparison: logic::Comparison) -> logic::Condition {
        logic::Condition::ArgAmount(self, comparison)
    }

    #[must_use]
    pub const fn is_counter(self, kind: terms::CounterId) -> logic::Condition {
        logic::Condition::ArgCounter(self, kind)
    }
}

#[atomic_delegates]
impl ArgId {
    #[must_use]
    pub fn exile(self) -> logic::Effect {}
}

#[rustfmt::skip]
impl ArgId {
    #[must_use]
    pub fn lose_life(self, amount: impl Into<terms::Amount>) -> logic::Effect {
        card_text::lose_life(amount).affected_by(self)
    }
}
