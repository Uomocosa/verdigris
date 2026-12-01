use bevy::prelude::Component;

use crate::cards;
use crate::counters;
use crate::keywords;
use crate::rules;
use crate::rules::traits::entity_component::EntityComponent;
use crate::turns;
use crate::zones;

#[must_use]
pub fn has<C: Component>() -> rules::Condition {
    rules::Condition::Has(rules::ComponentRef::of::<C>())
}

#[must_use]
pub const fn has_keyword(id: keywords::KeywordId) -> rules::Condition {
    rules::Condition::HasKeyword(id)
}

#[must_use]
pub const fn card_type(card: cards::CardType) -> rules::Condition {
    rules::Condition::CardType(card)
}

#[must_use]
pub const fn color(color: cards::Color) -> rules::Condition {
    rules::Condition::Color(color)
}

#[must_use]
pub const fn subtype(subtype: cards::SubtypeId) -> rules::Condition {
    rules::Condition::Subtype(subtype)
}

#[must_use]
pub const fn supertype(supertype: cards::Supertype) -> rules::Condition {
    rules::Condition::Supertype(supertype)
}

#[must_use]
pub const fn always() -> rules::Condition {
    rules::Condition::True
}

#[must_use]
pub fn never() -> rules::Condition {
    !rules::Condition::True
}

#[must_use]
pub const fn spell() -> rules::Condition {
    rules::Condition::Spell
}

#[must_use]
pub fn controlled_by(players: impl Into<rules::Players>) -> rules::Condition {
    rules::Condition::ControlledBy(players.into())
}

pub fn owned_by(players: impl Into<rules::Players>) -> rules::Condition {
    rules::Condition::OwnedBy(players.into())
}

#[must_use]
pub const fn enchanted() -> rules::Condition {
    rules::Condition::Enchanted
}

#[must_use]
pub const fn power() -> rules::Characteristic {
    rules::Characteristic::Power
}

#[must_use]
pub const fn toughness() -> rules::Characteristic {
    rules::Characteristic::Toughness
}

#[must_use]
pub const fn exactly(threshold: i32) -> rules::Comparison {
    rules::Comparison::Exactly(threshold)
}

#[must_use]
pub const fn greater_than(threshold: i32) -> rules::Comparison {
    rules::Comparison::GreaterThan(threshold)
}

#[must_use]
pub const fn less_than(threshold: i32) -> rules::Comparison {
    rules::Comparison::LessThan(threshold)
}

#[must_use]
pub fn points_to<C: EntityComponent>(role: impl Into<rules::ArgRef>) -> rules::Condition {
    rules::Condition::PointsTo(rules::ComponentRef::relation::<C>(), role.into())
}

#[must_use]
pub fn is(role: impl Into<rules::ArgRef>) -> rules::Condition {
    rules::Condition::Is(role.into())
}

#[must_use]
pub fn in_zone(zone: zones::Zone, role: impl Into<rules::ArgRef>) -> rules::Condition {
    rules::Condition::InZone(zone, role.into())
}

#[must_use]
pub const fn step_is(step: turns::Step) -> rules::Condition {
    rules::Condition::StepIs(step)
}

#[must_use]
pub fn main_phase() -> rules::Condition {
    rules::Condition::Any(vec![
        rules::Condition::StepIs(turns::Step::PrecombatMain),
        rules::Condition::StepIs(turns::Step::PostcombatMain),
    ])
}

#[must_use]
pub const fn stack_empty() -> rules::Condition {
    rules::Condition::StackEmpty
}

#[must_use]
pub const fn life() -> rules::PlayerQuantity {
    rules::PlayerQuantity::Life
}

#[must_use]
pub const fn counters(kind: counters::CounterId) -> rules::PlayerQuantity {
    rules::PlayerQuantity::Counters(kind)
}

#[must_use]
pub const fn damage(amount: u32) -> rules::Damage {
    rules::Damage(amount)
}

#[must_use]
pub const fn cards_in_hand() -> rules::PlayerQuantity {
    rules::PlayerQuantity::CardsInHand
}

#[must_use]
pub const fn cards_in_library() -> rules::PlayerQuantity {
    rules::PlayerQuantity::CardsInLibrary
}

#[must_use]
pub fn active_player(role: impl Into<rules::ArgRef>) -> rules::Condition {
    rules::Condition::ActivePlayer(role.into())
}

#[must_use]
pub fn has_priority(role: impl Into<rules::ArgRef>) -> rules::Condition {
    rules::Condition::HasPriority(role.into())
}

#[must_use]
pub fn land_play_available(who: impl Into<rules::ArgRef>) -> rules::Condition {
    rules::Condition::LandPlayAvailable(who.into())
}

#[must_use]
pub const fn count(id: rules::ArgId) -> rules::Count {
    rules::Count(id)
}

#[must_use]
pub const fn happened(pattern: rules::EventPattern) -> rules::Happened {
    rules::Happened(pattern)
}

#[must_use]
pub fn cast_by(players: impl Into<rules::Players>) -> rules::EventPattern {
    rules::EventPattern::Cast {
        caster: players.into(),
    }
}

#[must_use]
pub fn each(players: impl Into<rules::Players>) -> rules::Each {
    rules::Each(players.into())
}

#[must_use]
pub fn an(players: impl Into<rules::Players>) -> rules::An {
    rules::An(players.into())
}

#[must_use]
pub fn a(players: impl Into<rules::Players>) -> rules::An {
    rules::An(players.into())
}

#[must_use]
pub const fn forbid(condition: rules::Condition) -> rules::Forbidden {
    rules::Forbidden { condition }
}
