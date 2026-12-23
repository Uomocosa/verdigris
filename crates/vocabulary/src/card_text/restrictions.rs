use crate::BATTLEFIELD;
use crate::card_text;
use crate::events;
use crate::logic;

#[must_use]
pub const fn activating() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::Activate>(
        events::Activate::PERMANENT,
        events::Activate::PLAYER,
    )
}

#[must_use]
pub const fn players_casting() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::Cast>(events::Cast::CASTER, events::Cast::SPELL)
}

#[must_use]
pub const fn activating_player() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::Activate>(
        events::Activate::PLAYER,
        events::Activate::PERMANENT,
    )
}

#[must_use]
pub const fn attack() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::Attack>(
        events::Attack::ATTACKER,
        events::Attack::PLAYER,
    )
}

#[must_use]
pub const fn block() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::DeclareBlocker>(
        events::DeclareBlocker::BLOCKER,
        events::DeclareBlocker::ATTACKER,
    )
}

#[must_use]
pub const fn blocked() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::DeclareBlocker>(
        events::DeclareBlocker::ATTACKER,
        events::DeclareBlocker::BLOCKER,
    )
}

#[must_use]
pub const fn destroyed() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::Destroy>(
        events::Destroy::PERMANENT,
        events::Destroy::CAUSE,
    )
}

#[must_use]
pub const fn transformed() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::Transform>(
        events::Transform::PERMANENT,
        events::Transform::CAUSE,
    )
}

#[must_use]
pub const fn converted() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::Convert>(
        events::Convert::PERMANENT,
        events::Convert::CAUSE,
    )
}

#[must_use]
pub const fn targeted() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::BecomeTarget>(
        events::BecomeTarget::TARGET,
        events::BecomeTarget::TARGETED_BY,
    )
}

#[must_use]
pub const fn attached() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::Attach>(
        events::Attach::TARGET,
        events::Attach::OBJECT,
    )
}

#[must_use]
pub fn enter_the_battlefield() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::MoveToZone>(
        events::MoveToZone::OBJECT,
        events::MoveToZone::TO,
    )
    .as_long_as(&card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO))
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
