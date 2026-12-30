use crate::BATTLEFIELD;
use crate::card_text;
use crate::events;
use crate::logic;

#[must_use]
pub const fn activating() -> logic::CantRestriction<events::Activate> {
    logic::CantRestriction::<events::Activate>::from_roles(
        events::Activate::PERMANENT,
        events::Activate::PLAYER,
    )
}

#[must_use]
pub const fn cast_spells() -> logic::CantRestriction<events::Cast> {
    logic::CantRestriction::<events::Cast>::from_roles(events::Cast::CASTER, events::Cast::SPELL)
}

#[must_use]
pub const fn activating_player() -> logic::CantRestriction<events::Activate> {
    logic::CantRestriction::<events::Activate>::from_roles(
        events::Activate::PLAYER,
        events::Activate::PERMANENT,
    )
}

#[must_use]
pub const fn attack() -> logic::CantRestriction<events::Attack> {
    logic::CantRestriction::<events::Attack>::from_roles(
        events::Attack::ATTACKER,
        events::Attack::PLAYER,
    )
}

#[must_use]
pub const fn block() -> logic::CantRestriction<events::DeclareBlocker> {
    logic::CantRestriction::<events::DeclareBlocker>::from_roles(
        events::DeclareBlocker::BLOCKER,
        events::DeclareBlocker::ATTACKER,
    )
}

#[must_use]
pub const fn blocked() -> logic::CantRestriction<events::DeclareBlocker> {
    logic::CantRestriction::<events::DeclareBlocker>::from_roles(
        events::DeclareBlocker::ATTACKER,
        events::DeclareBlocker::BLOCKER,
    )
}

#[must_use]
pub const fn destroyed() -> logic::CantRestriction<events::Destroy> {
    logic::CantRestriction::<events::Destroy>::from_roles(
        events::Destroy::PERMANENT,
        events::Destroy::CAUSE,
    )
}

#[must_use]
pub const fn transformed() -> logic::CantRestriction<events::Transform> {
    logic::CantRestriction::<events::Transform>::from_roles(
        events::Transform::PERMANENT,
        events::Transform::CAUSE,
    )
}

#[must_use]
pub const fn converted() -> logic::CantRestriction<events::Convert> {
    logic::CantRestriction::<events::Convert>::from_roles(
        events::Convert::PERMANENT,
        events::Convert::CAUSE,
    )
}

#[must_use]
pub const fn targeted() -> logic::CantRestriction<events::BecomeTarget> {
    logic::CantRestriction::<events::BecomeTarget>::from_roles(
        events::BecomeTarget::TARGET,
        events::BecomeTarget::TARGETED_BY,
    )
}

#[must_use]
pub const fn attached() -> logic::CantRestriction<events::Attach> {
    logic::CantRestriction::<events::Attach>::from_roles(
        events::Attach::TARGET,
        events::Attach::OBJECT,
    )
}

#[must_use]
pub const fn attached_to() -> logic::CantRestriction<events::Attach> {
    logic::CantRestriction::<events::Attach>::from_roles(
        events::Attach::OBJECT,
        events::Attach::TARGET,
    )
}

#[must_use]
pub fn enter_the_battlefield() -> logic::CantRestriction<events::MoveToZone> {
    logic::CantRestriction::<events::MoveToZone>::from_roles(
        events::MoveToZone::OBJECT,
        events::MoveToZone::TO,
    )
    .as_long_as(card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO))
}

#[must_use]
pub const fn spells_or_abilities() -> SpellsOrAbilities {
    SpellsOrAbilities
}

pub struct SpellsOrAbilities;

impl SpellsOrAbilities {
    #[must_use]
    pub const fn your_opponents_control(self) -> logic::RestrictionFilter {
        logic::RestrictionFilter::OpponentControls
    }

    #[must_use]
    pub fn with(self, quality: impl Into<logic::Filter>) -> logic::RestrictionFilter {
        logic::RestrictionFilter::Quality(quality.into())
    }
}
