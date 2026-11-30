use crate::players;
use atomic_delegate_macros::atomic_delegate;
use bevy::prelude::Entity;

use crate::rules;
use vocabulary::rules::traits::event::Event;

pub const UNTAPPED: rules::RestrictionId = rules::RestrictionId::rule("test/untapped");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TestRule {
    pub attacker: Entity,
    pub player: players::PlayerId,
}

impl TestRule {
    pub const ATTACKER: rules::ArgId = rules::ArgId("attacker");
    pub const PLAYER: rules::ArgId = rules::ArgId("player");
    pub(crate) fn build_from(values: &[rules::ArgValue]) -> Option<Self> {
        let [attacker, player] = values else {
            return None;
        };
        Some(Self {
            attacker: attacker.entity()?,
            player: player.player()?,
        })
    }
}

#[rustfmt::skip]
impl vocabulary::rules::traits::event_args::EventArgs for TestRule {
    fn arg(&self, id: rules::ArgId) -> Option<rules::ArgValue> { self.lookup_arg(id) }
    fn args() -> &'static [rules::ArgId] { &[Self::ATTACKER, Self::PLAYER] }
    fn kinds() -> &'static [rules::ArgKind] { &[rules::ArgKind::Entity, rules::ArgKind::Player] }
    fn from_args(values: &[rules::ArgValue]) -> Option<Self> { Self::build_from(values) }
}

#[rustfmt::skip]
impl Event for TestRule {
    const ID: rules::EventId = rules::EventId("test/legality");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::PLAYER);

    #[atomic_delegate(TestRule, Event)]
    fn restrictions() -> Vec<rules::Restriction> {}
}

impl TestRule {
    pub(crate) fn lookup_arg(&self, id: rules::ArgId) -> Option<rules::ArgValue> {
        match *id {
            "attacker" => Some(rules::ArgValue::from(self.attacker)),
            "player" => Some(rules::ArgValue::from(self.player)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::rules;
    use vocabulary::rules::traits::event::Event;
    use vocabulary::rules::traits::event_args::EventArgs;

    use super::TestRule;
    use super::UNTAPPED;

    #[test]
    fn test_usage() {
        assert_eq!(TestRule::ID, rules::EventId("test/legality"));
        assert_eq!(TestRule::HOLDER, rules::ArgRef::Arg(TestRule::PLAYER));
        let restrictions = TestRule::restrictions();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, UNTAPPED);
        assert_eq!(
            restrictions[0].condition,
            (!rules::has::<cards::Tapped>()).of(TestRule::ATTACKER)
        );
        assert_eq!(TestRule::args(), &[TestRule::ATTACKER, TestRule::PLAYER,]);
    }
}
