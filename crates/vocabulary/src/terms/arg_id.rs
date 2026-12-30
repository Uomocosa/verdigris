use crate::card_text;
use crate::logic;
use crate::logic::entity_component::EntityComponent;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Component;
use derive_more::Deref;

/// The name of one slot in an event's argument list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize)]
pub struct ArgId(pub &'static str);

impl<'de> serde::Deserialize<'de> for ArgId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        static INTERNED: std::sync::OnceLock<
            std::sync::Mutex<std::collections::HashSet<&'static str>>,
        > = std::sync::OnceLock::new();
        let owned = <String as serde::Deserialize>::deserialize(deserializer)?;
        let interned =
            INTERNED.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
        let mut guard = interned.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(existing) = guard.get(owned.as_str()) {
            let existing = *existing;
            drop(guard);
            return Ok(Self(existing));
        }
        let leaked: &'static str = Box::leak(owned.into_boxed_str());
        guard.insert(leaked);
        drop(guard);
        Ok(Self(leaked))
    }
}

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
    pub fn is_a(self, what: impl Into<logic::Filter>) -> logic::Condition {
        what.into().of(self)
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

    /// 702.159a: this amount is equal to a number lit up on `on` (717.1).
    #[must_use]
    pub fn is_lit_up_on(self, on: impl Into<terms::ArgRef>) -> logic::Condition {
        logic::Condition::ArgLitUpOn(self, on.into())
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
    pub fn lose_life(self, amount: impl Into<terms::Amount>) -> card_text::LoseLifeEffect {
        card_text::lose_life(amount).affected_by(self).into()
    }
}

impl ArgId {
    /// The object this role names is controlled by one of these players / by this role's controller
    /// (108.4).
    #[must_use]
    pub fn controlled_by(self, who: impl Into<logic::Controllers>) -> logic::Condition {
        match who.into() {
            logic::Controllers::Players(set) => card_text::controlled_by(set).of(self),
            logic::Controllers::Role(role) => {
                card_text::points_to::<terms::Controller>(role).of(self)
            }
            logic::Controllers::Target(target) => {
                logic::Condition::ControlledByTarget(Box::new(target)).of(self)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::ArgId;

    #[test]
    fn test_usage() {
        let id = ArgId("spell_or_ability");
        assert_eq!(id.controller(), terms::ArgRef::ControllerOf(id));
        assert_eq!(id.owner(), terms::ArgRef::OwnerOf(id));
        assert_eq!(
            id.has(terms::KeywordId("702.9/flying")),
            card_text::has_keyword(terms::KeywordId("702.9/flying")).of(id)
        );
        assert_eq!(
            id.exile(),
            logic::Effect {
                kind: terms::EffectKind::Exile,
                follow_ups: [None, None, None, None],
                then: None,
                duration: terms::Duration::Instant,
                target: None,
                affected: None,
                may: None,
                object: Some(id.into()),
            }
        );
        assert_eq!(
            id.is::<terms::Creature>(),
            card_text::has::<terms::Creature>().of(id)
        );
        assert_eq!(
            card_text::recipient().is_a(crate::PLAYER),
            logic::Filter::from(crate::PLAYER).of(card_text::recipient())
        );
        assert_eq!(
            id.is_amount(terms::Value(2).or_more()),
            logic::Condition::ArgAmount(id, logic::Comparison::OrMore(2)),
        );
        assert_eq!(
            id.is_lit_up_on(crate::THIS),
            logic::Condition::ArgLitUpOn(id, terms::ArgRef::from(crate::THIS))
        );
    }
    #[test]
    fn builders_name_the_condition_on_the_argument() {
        let card = ArgId("card");
        let player = ArgId("player");
        assert_eq!(
            card.is_a(terms::CardType::Land),
            card_text::card_type(terms::CardType::Land).of(card)
        );
        assert_eq!(
            card.is_in(HAND.of(player)),
            card_text::in_zone(HAND.of(player)).of(card)
        );
        assert_eq!(
            card.is_owned_by(player),
            card_text::points_to::<terms::Owner>(player).of(card)
        );
        assert_eq!(
            card.controlled_by(player),
            card_text::points_to::<terms::Controller>(player).of(card)
        );
        assert_eq!(
            card.points_to::<logic::Blocking>(player),
            card_text::points_to::<logic::Blocking>(player).of(card)
        );
        assert_eq!(player.has_priority(), card_text::has_priority(player));
        assert_eq!(player.is_active(), card_text::active_player(player));
        assert_eq!(
            player.can_play_a_land(),
            card_text::land_play_available(player)
        );
    }
}
