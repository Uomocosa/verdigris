use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use atomic_delegate_macros::atomic_delegate;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the damage amount is zero (CR 120.8).
pub const ZERO_DAMAGE: logic::RestrictionId = logic::RestrictionId::rule("120.8/zero-damage");

/// The CR 120.3 game action of a source dealing damage to a recipient.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct DealDamage {
    #[arg]
    pub source: Entity,
    #[arg]
    pub recipient: Entity,
    #[arg]
    pub amount: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for DealDamage {
    const ID: terms::EventId = terms::EventId("120.3/deal-damage");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::SOURCE);

    #[rustfmt::skip]
    fn affected(&self) -> Vec<Entity> { vec![self.recipient] }

    #[atomic_delegate(DealDamage, Event)]
    fn prevented(&self, prevented: u32) -> Option<Self> {}
}

#[cfg(test)]
mod tests {
    use crate::RESOLUTION_CAUSE;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::DealDamage;

    #[test]
    fn deal_damage_args_are_bound() {
        let source = Entity::PLACEHOLDER;
        let recipient = Entity::from_raw_u32(1).unwrap();
        let event = DealDamage {
            source,
            recipient,
            amount: 3,
            cause: RESOLUTION_CAUSE,
        };
        assert_eq!(
            event.arg(DealDamage::RECIPIENT),
            Some(logic::ArgValue::Entity(recipient))
        );
        assert_eq!(DealDamage::ID, terms::EventId("120.3/deal-damage"));
        assert_eq!(DealDamage::HOLDER, terms::ArgRef::Arg(DealDamage::SOURCE));
        assert_eq!(
            event.arg(DealDamage::SOURCE),
            Some(logic::ArgValue::Entity(source))
        );
        assert_eq!(
            event.arg(DealDamage::AMOUNT),
            Some(logic::ArgValue::Amount(3))
        );
        assert_eq!(
            DealDamage::args(),
            &[
                DealDamage::SOURCE,
                DealDamage::RECIPIENT,
                DealDamage::AMOUNT,
                DealDamage::CAUSE,
            ]
        );
    }
}
