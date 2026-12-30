use crate::card_text;
use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::CREATURE_TYPES;
use crate::events;

/// The objects or players an ability applies to.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct Filter(logic::Condition);

#[rustfmt::skip]
impl From<logic::Condition> for Filter {
    fn from(condition: logic::Condition) -> Self { Self(condition) }
}

#[rustfmt::skip]
impl From<Filter> for logic::Condition {
    fn from(filter: Filter) -> Self { (*filter).clone() }
}

#[rustfmt::skip]
impl From<logic::Players> for Filter {
    fn from(players: logic::Players) -> Self { Self(logic::Condition::IsOneOfThesePlayers(players)) }
}

#[rustfmt::skip]
impl From<terms::An> for Filter {
    fn from(an: terms::An) -> Self { Self::from(*an) }
}

#[rustfmt::skip]
impl From<logic::You> for Filter {
    fn from(you: logic::You) -> Self { Self::from(logic::Players::from(you)) }
}

#[rustfmt::skip]
impl From<&logic::ObjectsGroup> for Filter {
    fn from(group: &logic::ObjectsGroup) -> Self { (**group).clone() }
}

#[rustfmt::skip]
impl From<&logic::PlayersGroup> for Filter {
    fn from(group: &logic::PlayersGroup) -> Self { Self::from(**group) }
}

#[rustfmt::skip]
impl From<terms::This> for Filter {
    fn from(_: terms::This) -> Self { Self::source() }
}

#[rustfmt::skip]
impl From<terms::CardType> for Filter {
    fn from(card_type: terms::CardType) -> Self { Self::card_type(card_type) }
}

impl Filter {
    /// Wrap a condition asked of each object as a filter.
    #[must_use]
    pub(crate) const fn from_condition(condition: logic::Condition) -> Self {
        Self(condition)
    }

    #[must_use]
    pub const fn card_type(card: terms::CardType) -> Self {
        Self(card_text::conditions::card_type(card))
    }

    #[must_use]
    pub const fn color(color: terms::Color) -> Self {
        Self(card_text::conditions::color(color))
    }

    #[must_use]
    pub const fn subtype(subtype: terms::SubtypeId) -> Self {
        Self(card_text::conditions::subtype(subtype))
    }

    #[must_use]
    pub const fn supertype(supertype: terms::Supertype) -> Self {
        Self(card_text::conditions::supertype(supertype))
    }

    #[must_use]
    pub const fn permanent() -> Self {
        Self(card_text::has::<terms::OnBattlefield>())
    }

    #[must_use]
    pub const fn spell() -> Self {
        Self(card_text::conditions::spell())
    }

    #[must_use]
    pub const fn player() -> Self {
        Self(card_text::has::<terms::Player>())
    }

    #[must_use]
    pub fn source() -> Self {
        Self(card_text::is(terms::ArgRef::SourceOf(
            events::AbilityContext::SPELL_OR_ABILITY,
        )))
    }

    #[must_use]
    pub const fn enchanted() -> Self {
        Self(card_text::enchanted())
    }

    #[must_use]
    pub const fn equipped() -> Self {
        Self(card_text::conditions::equipped())
    }

    #[must_use]
    pub fn controlled_by(who: impl Into<logic::Controllers>) -> Self {
        Self(card_text::conditions::controlled_by(who))
    }

    #[must_use]
    pub fn owned_by(players: impl Into<logic::Players>) -> Self {
        Self(card_text::conditions::owned_by(players))
    }

    #[must_use]
    pub fn from_in_zone(zone: impl Into<terms::Zone>) -> Self {
        Self(card_text::in_zone(zone))
    }

    /// This filter, in the stated zone: stating a zone replaces the battlefield a type word
    /// carries (109.2), instead of adding a second zone that could never match.
    ///
    /// 109.2a If a spell or ability uses a description of an object that includes the word
    /// “card” and the name of a zone, it means a card matching that description in the stated
    /// zone.
    #[must_use]
    pub fn in_zone(self, zone: impl Into<terms::Zone>) -> Self {
        let zone = zone.into();
        let stripped = (*self).clone().without_battlefield();
        if stripped == logic::Condition::True {
            Self::from_in_zone(zone)
        } else {
            Self(stripped & card_text::in_zone(zone))
        }
    }

    #[must_use]
    pub const fn token() -> Self {
        Self(card_text::has::<terms::Token>())
    }

    #[must_use]
    pub fn card() -> Self {
        Self(card_text::has::<logic::CardDefinition>()) & !Self::token()
    }

    #[must_use]
    pub const fn attacking() -> Self {
        Self(card_text::has::<terms::Attacking>())
    }

    #[must_use]
    pub fn blocking_or_blocked_by(who: impl Into<terms::ArgRef>) -> Self {
        let who = who.into();
        Self(
            card_text::points_to::<logic::Blocking>(who)
                | card_text::points_to::<logic::BlockedBy>(who),
        )
    }

    #[must_use]
    pub const fn has_keyword(id: terms::KeywordId) -> Self {
        Self(card_text::has_keyword(id))
    }

    /// The objects that share at least one creature type with the referenced object (CR 702.76a).
    #[must_use]
    pub fn sharing_a_creature_type_with(who: impl Into<terms::ArgRef>) -> Self {
        let who = who.into();
        Self(logic::Condition::Any(
            CREATURE_TYPES
                .iter()
                .copied()
                .map(|subtype| {
                    logic::Condition::Subtype(subtype) & logic::Condition::Subtype(subtype).of(who)
                })
                .collect(),
        ))
    }

    /// The objects that share at least one color with the referenced object (CR 105.1).
    #[must_use]
    pub fn sharing_a_color_with(who: impl Into<terms::ArgRef>) -> Self {
        let who = who.into();
        Self(logic::Condition::Any(
            [
                terms::Color::White,
                terms::Color::Blue,
                terms::Color::Black,
                terms::Color::Red,
                terms::Color::Green,
            ]
            .into_iter()
            .map(|color| logic::Condition::Color(color) & logic::Condition::Color(color).of(who))
            .collect(),
        ))
    }
}

#[atomic_delegates]
impl Filter {
    /// "Whenever [a filter] ..." with a definition: `creature().provided(ATTACK)`.
    /// The trigger carries the role set of the event that backs the definition.
    #[must_use]
    pub fn provided<E: logic::RoleSet>(
        self,
        definition: logic::Definition<E>,
    ) -> card_text::abilities::typed_trigger::TypedTrigger<E> {
    }

    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {}
}

#[rustfmt::skip]
impl std::ops::Not for Filter {
    type Output = Self;
    fn not(self) -> Self { Self(!(*self).clone()) }
}

#[rustfmt::skip]
impl std::ops::BitAnd for Filter {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self((*self).clone() & (*rhs).clone()) }
}

#[rustfmt::skip]
impl std::ops::BitAnd<logic::Condition> for Filter {
    type Output = Self;
    fn bitand(self, rhs: logic::Condition) -> Self { Self((*self).clone() & rhs) }
}

/// 109.2b If a spell or ability uses a description of an object that includes the word “spell,” it means a spell matching that description on the stack.
///
/// A type constant joined to a filter adds only the type, never a zone: `spell() & CREATURE`
/// is a creature spell (109.2b), and `!CREATURE` is its negation. Written bare, `CREATURE &
/// ELEMENTAL` stays a `TypeLine` (205.1), as `becomes(..)` uses it.
#[rustfmt::skip]
impl std::ops::BitAnd<terms::CardType> for Filter {
    type Output = Self;
    fn bitand(self, rhs: terms::CardType) -> Self { self & Self::card_type(rhs) }
}

#[rustfmt::skip]
impl std::ops::BitAnd<terms::Supertype> for Filter {
    type Output = Self;
    fn bitand(self, rhs: terms::Supertype) -> Self { self & Self::supertype(rhs) }
}

#[rustfmt::skip]
impl std::ops::BitAnd<terms::SubtypeId> for Filter {
    type Output = Self;
    fn bitand(self, rhs: terms::SubtypeId) -> Self { self & Self::subtype(rhs) }
}

#[rustfmt::skip]
impl std::ops::Not for terms::CardType {
    type Output = Filter;
    fn not(self) -> Filter { !Filter::card_type(self) }
}

#[rustfmt::skip]
impl std::ops::Not for terms::Supertype {
    type Output = Filter;
    fn not(self) -> Filter { !Filter::supertype(self) }
}

#[rustfmt::skip]
impl std::ops::Not for terms::SubtypeId {
    type Output = Filter;
    fn not(self) -> Filter { !Filter::subtype(self) }
}

#[rustfmt::skip]
impl std::ops::BitOr for Filter {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self((*self).clone() | (*rhs).clone()) }
}

#[rustfmt::skip]
impl Filter {
    #[must_use]
    pub fn of(self, who: impl Into<terms::Subject>) -> logic::Condition {
        (*self).clone().of(who)
    }
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::CAST;
    use crate::DIE;
    use crate::card_text;
    use crate::events;
    use crate::logic;

    use crate::terms;

    #[test]
    fn test_usage() {
        let filter =
            logic::Filter::permanent() & logic::Filter::card_type(terms::CardType::Creature);
        assert_eq!(
            filter,
            logic::Filter::permanent() & logic::Filter::card_type(terms::CardType::Creature)
        );
        assert_eq!(
            logic::Filter::from(logic::Players::You),
            logic::Filter::from_condition(logic::Condition::IsOneOfThesePlayers(
                logic::Players::You
            ))
        );
        assert_eq!(
            logic::Filter::permanent() & logic::Filter::card_type(terms::CardType::Land),
            logic::Filter::permanent() & logic::Condition::CardType(terms::CardType::Land)
        );
        assert_eq!(!logic::Filter::token(), !logic::Filter::token());
        assert_eq!(logic::Filter::card(), logic::Filter::card());
        assert_ne!(logic::Filter::card(), logic::Filter::token());
        assert_eq!(
            terms::TriggerEvent::from(logic::Filter::permanent().provided(ATTACK)),
            terms::TriggerEvent::Provided {
                subject: logic::Filter::permanent(),
                definition: ATTACK.into(),
            }
        );
        assert_eq!(
            terms::TriggerEvent::from(logic::Filter::spell().provided(CAST)),
            terms::TriggerEvent::Provided {
                subject: logic::Filter::spell(),
                definition: CAST.into(),
            }
        );
        assert_eq!(
            logic::Filter::owned_by(logic::Players::You),
            logic::Filter::owned_by(logic::Players::You)
        );
        assert_eq!(
            card_text::creature().in_zone(crate::HAND.of(crate::YOU)),
            logic::Filter::card_type(terms::CardType::Creature)
                & logic::Filter::from_in_zone(crate::HAND.of(crate::YOU)),
            "109.2: a stated zone replaces the battlefield, it is not added to it"
        );
        assert_eq!(
            card_text::artifact().in_zone(crate::GRAVEYARD.of(crate::YOU)),
            logic::Filter::card_type(terms::CardType::Artifact)
                & logic::Filter::from_in_zone(crate::GRAVEYARD.of(crate::YOU))
        );
        assert_eq!(
            card_text::permanent().in_zone(crate::LIBRARY.of(crate::YOU)),
            logic::Filter::from_in_zone(crate::LIBRARY.of(crate::YOU))
        );
        assert_eq!(
            card_text::artifact(),
            logic::Filter::permanent() & logic::Filter::card_type(terms::CardType::Artifact),
            "109.2: artifact() means a permanent on the battlefield, like creature()"
        );
        let died = card_text::happened(card_text::creature().provided(DIE));
        let logic::EventPattern::Provided(provided) = &*died else {
            panic!("provided(DIE) builds a Provided pattern");
        };
        assert_eq!(provided.definition, logic::Condition::from(DIE));
        let attacker = events::DeclareBlocker::ATTACKER;
        assert_eq!(
            *logic::Filter::sharing_a_creature_type_with(attacker),
            logic::Condition::Any(
                crate::CREATURE_TYPES
                    .iter()
                    .copied()
                    .map(|subtype| logic::Condition::Subtype(subtype)
                        & logic::Condition::Subtype(subtype).of(attacker))
                    .collect()
            )
        );
        assert_eq!(
            *logic::Filter::sharing_a_color_with(attacker),
            logic::Condition::Any(
                [
                    terms::Color::White,
                    terms::Color::Blue,
                    terms::Color::Black,
                    terms::Color::Red,
                    terms::Color::Green,
                ]
                .into_iter()
                .map(|color| {
                    logic::Condition::Color(color) & logic::Condition::Color(color).of(attacker)
                })
                .collect()
            )
        );
    }

    #[test]
    fn type_constants_equal_the_glued_filters() {
        assert_eq!(
            card_text::spell() & crate::CREATURE,
            logic::Filter::spell() & logic::Filter::card_type(terms::CardType::Creature)
        );
        assert_eq!(
            card_text::spell() & !crate::CREATURE,
            logic::Filter::spell() & !logic::Filter::card_type(terms::CardType::Creature)
        );
        assert_eq!(
            card_text::spell() & crate::INSTANT,
            logic::Filter::spell() & logic::Filter::card_type(terms::CardType::Instant)
        );
        assert_eq!(
            card_text::spell() & crate::ENCHANTMENT,
            logic::Filter::spell() & logic::Filter::card_type(terms::CardType::Enchantment)
        );
        assert_eq!(
            card_text::creature() & !card_text::black(),
            card_text::creature() & !logic::Filter::color(terms::Color::Black)
        );
        assert_eq!(
            card_text::another(card_text::creature()),
            card_text::creature() & !logic::Filter::source()
        );
        assert_eq!(
            card_text::another(card_text::permanent()),
            card_text::permanent() & !logic::Filter::source()
        );
        assert_eq!(
            card_text::permanent() & crate::LEGENDARY,
            logic::Filter::permanent() & logic::Filter::supertype(terms::Supertype::Legendary)
        );
        assert_eq!(
            card_text::creature() & !crate::ELEMENTAL,
            card_text::creature() & !logic::Filter::subtype(crate::ELEMENTAL)
        );
        assert_eq!(
            card_text::spell() & !crate::LEGENDARY,
            card_text::spell() & !logic::Filter::supertype(terms::Supertype::Legendary)
        );
    }
}
