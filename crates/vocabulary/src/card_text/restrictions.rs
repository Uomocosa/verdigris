use crate::events;
use crate::logic;
use crate::terms;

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
pub const fn targeted() -> logic::CantRestriction {
    logic::CantRestriction::from_roles::<events::BecomeTarget>(
        events::BecomeTarget::TARGET,
        events::BecomeTarget::SPELL_OR_ABILITY,
    )
}

#[must_use]
pub const fn creatures() -> CreatureFilter {
    CreatureFilter {
        keywords: Vec::new(),
        without: None,
    }
}

#[must_use]
pub const fn spells_or_abilities() -> SpellsOrAbilities {
    SpellsOrAbilities
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CreatureFilter {
    pub(crate) keywords: Vec<terms::KeywordId>,
    pub(crate) without: Option<terms::KeywordId>,
}

impl CreatureFilter {
    #[must_use]
    pub fn with(mut self, keyword: impl Into<terms::KeywordId>) -> Self {
        self.keywords.push(keyword.into());
        self
    }

    #[must_use]
    pub fn or_with(self, keyword: impl Into<terms::KeywordId>) -> Self {
        self.with(keyword)
    }

    #[must_use]
    pub fn without(mut self, keyword: impl Into<terms::KeywordId>) -> Self {
        self.without = Some(keyword.into());
        self
    }
}

pub struct SpellsOrAbilities;

impl SpellsOrAbilities {
    #[must_use]
    pub const fn your_opponents_control(self) -> logic::RestrictionFilter {
        logic::RestrictionFilter::OpponentControls
    }
}
