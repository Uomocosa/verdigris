use crate::EXILE;
use crate::THIS;
use crate::card_text;
use crate::events;
use crate::keywords;
use crate::logic;
use crate::logic::entity_component::EntityComponent;
use crate::terms;
use bevy::prelude::Component;

#[must_use]
pub fn has<C: Component>() -> logic::Condition {
    logic::Condition::Has(logic::ComponentRef::of::<C>())
}

#[must_use]
pub const fn has_keyword(id: terms::KeywordId) -> logic::Condition {
    logic::Condition::HasKeyword(id)
}

#[must_use]
pub const fn card_type(card: terms::CardType) -> logic::Condition {
    logic::Condition::CardType(card)
}

#[must_use]
pub const fn color(color: terms::Color) -> logic::Condition {
    logic::Condition::Color(color)
}

#[must_use]
pub const fn subtype(subtype: terms::SubtypeId) -> logic::Condition {
    logic::Condition::Subtype(subtype)
}

#[must_use]
pub const fn supertype(supertype: terms::Supertype) -> logic::Condition {
    logic::Condition::Supertype(supertype)
}

#[must_use]
pub const fn always() -> logic::Condition {
    logic::Condition::True
}

#[must_use]
pub fn never() -> logic::Condition {
    !logic::Condition::True
}

#[must_use]
pub const fn spell() -> logic::Condition {
    logic::Condition::Spell
}

#[must_use]
pub const fn represented_by_card() -> logic::Condition {
    logic::Condition::RepresentedByCard
}

#[must_use]
pub fn controlled_by(who: impl Into<logic::Controllers>) -> logic::Condition {
    match who.into() {
        logic::Controllers::Players(players) => logic::Condition::ControlledBy(players),
        logic::Controllers::Role(reference) => points_to::<terms::Controller>(reference),
        logic::Controllers::Target(target) => {
            logic::Condition::ControlledByTarget(Box::new(target))
        }
    }
}

pub fn owned_by(players: impl Into<logic::Players>) -> logic::Condition {
    logic::Condition::OwnedBy(players.into())
}

#[must_use]
pub const fn enchanted() -> logic::Condition {
    logic::Condition::Enchanted
}

#[must_use]
pub const fn equipped() -> logic::Condition {
    logic::Condition::Enchanted
}

#[must_use]
pub const fn attacked_by(_: terms::This) -> logic::Condition {
    logic::Condition::Is(terms::ArgRef::DefendingPlayerOf(
        events::AssignCombatDamage::SOURCE,
    ))
}

#[must_use]
pub const fn power() -> terms::Characteristic {
    terms::Characteristic::Power
}

#[must_use]
pub const fn toughness() -> terms::Characteristic {
    terms::Characteristic::Toughness
}

#[must_use]
pub fn name_is(name: &str) -> logic::Condition {
    logic::Condition::NameIs(terms::CardName(name.to_owned()))
}

#[must_use]
pub fn chosen_name_of(reference: impl Into<terms::ArgRef>) -> logic::Condition {
    logic::Condition::ChosenNameOf(reference.into())
}

#[must_use]
pub fn same_name_as(reference: impl Into<terms::ArgRef>) -> logic::Condition {
    logic::Condition::SameNameAs(reference.into())
}

#[must_use]
pub const fn mana_value() -> terms::Characteristic {
    terms::Characteristic::ManaValue
}

#[must_use]
pub fn exactly(threshold: impl Into<logic::ComparisonThreshold>) -> logic::Comparison {
    match threshold.into() {
        logic::ComparisonThreshold::Fixed(value) => logic::Comparison::Exactly(value),
        logic::ComparisonThreshold::Characteristic(of) => {
            logic::Comparison::Characteristic(frogmyr::CmpOp::Eq, of)
        }
        logic::ComparisonThreshold::PlayerQuantity(of) => {
            logic::Comparison::PlayerQuantity(frogmyr::CmpOp::Eq, of)
        }
    }
}

#[must_use]
pub fn at_least(threshold: impl Into<logic::ComparisonThreshold>) -> logic::Comparison {
    match threshold.into() {
        logic::ComparisonThreshold::Fixed(value) => logic::Comparison::OrMore(value),
        logic::ComparisonThreshold::Characteristic(of) => {
            logic::Comparison::Characteristic(frogmyr::CmpOp::Ge, of)
        }
        logic::ComparisonThreshold::PlayerQuantity(of) => {
            logic::Comparison::PlayerQuantity(frogmyr::CmpOp::Ge, of)
        }
    }
}

#[must_use]
pub fn at_most(threshold: impl Into<logic::ComparisonThreshold>) -> logic::Comparison {
    match threshold.into() {
        logic::ComparisonThreshold::Fixed(value) => logic::Comparison::OrLess(value),
        logic::ComparisonThreshold::Characteristic(of) => {
            logic::Comparison::Characteristic(frogmyr::CmpOp::Le, of)
        }
        logic::ComparisonThreshold::PlayerQuantity(of) => {
            logic::Comparison::PlayerQuantity(frogmyr::CmpOp::Le, of)
        }
    }
}

#[must_use]
pub fn greater_than(threshold: impl Into<logic::ComparisonThreshold>) -> logic::Comparison {
    match threshold.into() {
        logic::ComparisonThreshold::Fixed(value) => logic::Comparison::GreaterThan(value),
        logic::ComparisonThreshold::Characteristic(of) => {
            logic::Comparison::Characteristic(frogmyr::CmpOp::Gt, of)
        }
        logic::ComparisonThreshold::PlayerQuantity(of) => {
            logic::Comparison::PlayerQuantity(frogmyr::CmpOp::Gt, of)
        }
    }
}

#[must_use]
pub fn less_than(threshold: impl Into<logic::ComparisonThreshold>) -> logic::Comparison {
    match threshold.into() {
        logic::ComparisonThreshold::Fixed(value) => logic::Comparison::LessThan(value),
        logic::ComparisonThreshold::Characteristic(of) => {
            logic::Comparison::Characteristic(frogmyr::CmpOp::Lt, of)
        }
        logic::ComparisonThreshold::PlayerQuantity(of) => {
            logic::Comparison::PlayerQuantity(frogmyr::CmpOp::Lt, of)
        }
    }
}

#[must_use]
pub fn points_to<C: EntityComponent>(role: impl Into<terms::ArgRef>) -> logic::Condition {
    logic::Condition::PointsTo(logic::ComponentRef::relation::<C>(), role.into())
}

pub fn linked_to(
    designation: terms::Designation,
    role: impl Into<terms::ArgRef>,
) -> logic::Condition {
    logic::Condition::LinkedTo(designation, role.into())
}

#[must_use]
pub fn haunted_by(role: impl Into<terms::ArgRef>) -> logic::Condition {
    linked_to(keywords::haunt::HAUNTING, role)
}

#[must_use]
pub fn related_to(
    designation: terms::Designation,
    role: impl Into<terms::ArgRef>,
) -> logic::Condition {
    logic::Condition::LinkedTo(designation, role.into())
}

#[must_use]
pub fn is(role: impl Into<terms::ArgRef>) -> logic::Condition {
    logic::Condition::Is(role.into())
}

#[must_use]
pub fn in_zone(zone: terms::Zone) -> logic::Condition {
    match zone {
        terms::Zone::Owned { name, of } => match of {
            terms::Subject::One(reference) => logic::Condition::InZone(*name, reference),
            terms::Subject::Each(players) | terms::Subject::An(players) => {
                logic::Condition::InZoneOf(*name, players)
            }
        },
        terms::Zone::Battlefield { name, under } => logic::Condition::InZone(*name, under),
        terms::Zone::Exile => {
            logic::Condition::InZoneOf(terms::ZoneName::Exile, logic::Players::All)
        }
        terms::Zone::Stack => {
            logic::Condition::InZoneOf(terms::ZoneName::Stack, logic::Players::All)
        }
    }
}

#[must_use]
pub fn was_cast_from(zone: impl Into<terms::ZoneName>) -> logic::Condition {
    logic::Condition::CastFromZone(zone.into())
}

#[must_use]
pub fn zone_is(zone: impl Into<terms::ZoneName>) -> logic::Condition {
    logic::Condition::ZoneIs(zone.into())
}

#[must_use]
pub const fn step_is(step: logic::Step) -> logic::Condition {
    logic::Condition::StepIs(step)
}

#[must_use]
pub const fn day_night_is(day_night: terms::DayNight) -> logic::Condition {
    logic::Condition::DayNightIs(day_night)
}

pub const FRONT_FACE_UP: logic::Condition = logic::Condition::FaceIs(terms::Face::Front);

pub const BACK_FACE_UP: logic::Condition = logic::Condition::FaceIs(terms::Face::Back);

#[must_use]
pub fn main_phase() -> logic::Condition {
    logic::Condition::Any(vec![
        logic::Condition::StepIs(logic::Step::PrecombatMain),
        logic::Condition::StepIs(logic::Step::PostcombatMain),
    ])
}

#[must_use]
pub const fn stack_empty() -> logic::Condition {
    logic::Condition::StackEmpty
}

#[must_use]
pub const fn could_begin_to_cast() -> logic::Condition {
    logic::Condition::CouldBeginToCast
}

#[must_use]
pub const fn life() -> terms::PlayerQuantity {
    terms::PlayerQuantity::Life
}

#[must_use]
pub const fn counters(kind: terms::CounterId) -> terms::PlayerQuantity {
    terms::PlayerQuantity::Counters(kind)
}

#[must_use]
pub const fn tapped_creature_power() -> terms::Amount {
    terms::Amount::TappedCreaturePower
}

#[must_use]
pub fn cost_of(id: terms::KeywordId) -> terms::PaidCost {
    terms::PaidCost {
        id,
        instance: 0,
        object: THIS.into(),
    }
}

#[must_use]
pub const fn paid_with(id: terms::KeywordId) -> terms::PaidWith {
    terms::PaidWith { id, instance: 0 }
}

#[must_use]
pub fn entering_choice(id: terms::KeywordId) -> terms::EnteringChoiceMade {
    terms::EnteringChoiceMade {
        id,
        instance: 0,
        object: THIS.into(),
    }
}

#[must_use]
pub fn damage(amount: impl Into<terms::Amount>) -> terms::rule_damage::Damage {
    terms::rule_damage::Damage(amount.into())
}

#[must_use]
pub const fn cards_in_hand() -> terms::PlayerQuantity {
    terms::PlayerQuantity::CardsInHand
}

#[must_use]
pub const fn cards_in_library() -> terms::PlayerQuantity {
    terms::PlayerQuantity::CardsInLibrary
}

#[must_use]
pub const fn speed() -> terms::PlayerQuantity {
    terms::PlayerQuantity::Speed
}

#[must_use]
pub fn active_player(role: impl Into<terms::ArgRef>) -> logic::Condition {
    logic::Condition::ActivePlayer(role.into())
}

#[must_use]
pub fn during_your_turn() -> logic::Condition {
    active_player(THIS)
}

#[must_use]
pub fn exiled_this_turn() -> terms::HappenedWithin {
    happened(card_text::put_into(EXILE)).within(terms::THIS_TURN)
}

#[must_use]
pub fn has_priority(role: impl Into<terms::ArgRef>) -> logic::Condition {
    logic::Condition::HasPriority(role.into())
}

#[must_use]
pub fn land_play_available(who: impl Into<terms::ArgRef>) -> logic::Condition {
    logic::Condition::LandPlayAvailable(who.into())
}

#[must_use]
pub fn count(what: impl Into<terms::Count>) -> terms::Count {
    what.into()
}

#[must_use]
pub fn happened(pattern: impl Into<logic::EventPattern>) -> terms::Happened {
    terms::Happened(pattern.into())
}

#[must_use]
pub fn each(subjects: impl Into<logic::Each>) -> logic::Each {
    subjects.into()
}

#[must_use]
pub fn an(players: impl Into<logic::Players>) -> terms::An {
    terms::An(players.into())
}

#[must_use]
pub fn a(players: impl Into<logic::Players>) -> terms::An {
    terms::An(players.into())
}

#[must_use]
pub const fn forbid(condition: logic::Condition) -> logic::Forbidden {
    logic::Forbidden(condition)
}
