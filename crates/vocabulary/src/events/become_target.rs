use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 601.2c game action of becoming the target of a spell or ability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct BecomeTarget {
    #[arg]
    pub target: terms::ObjectOrPlayer,
    #[arg]
    pub targeted_by: Entity,
}

impl Event for BecomeTarget {
    const ID: terms::EventId = terms::EventId("601.2c/become-target");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::TARGET);
}

#[rustfmt::skip]
impl From<BecomeTargetRoles> for terms::ArgRef {
    fn from(_: BecomeTargetRoles) -> Self {
        Self::TriggerArg(BecomeTarget::TARGETED_BY)
    }
}

impl BecomeTargetRoles {
    /// 702.21a Ward is a triggered ability. Ward [cost] means “Whenever this permanent becomes the
    /// target of a spell or ability an opponent controls, counter that spell or ability unless that
    /// player pays [cost].”
    #[must_use]
    pub fn spell_or_ability(self) -> terms::ArgRef {
        self.into()
    }
}
