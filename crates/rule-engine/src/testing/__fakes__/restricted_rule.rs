use crate::players;
use bevy::prelude::Entity;

use crate::rules;
use crate::testing;
use vocabulary::rules::traits::event::Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RestrictedRule {
    pub attacker: Entity,
    pub player: players::PlayerId,
}

impl RestrictedRule {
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
impl vocabulary::rules::traits::event_args::EventArgs for RestrictedRule {
    fn arg(&self, id: rules::ArgId) -> Option<rules::ArgValue> { self.lookup_arg(id) }
    fn args() -> &'static [rules::ArgId] { &[Self::ATTACKER, Self::PLAYER] }
    fn kinds() -> &'static [rules::ArgKind] { &[rules::ArgKind::Entity, rules::ArgKind::Player] }
    fn from_args(values: &[rules::ArgValue]) -> Option<Self> { Self::build_from(values) }
}

#[rustfmt::skip]
impl Event for RestrictedRule {
    const ID: rules::EventId = rules::EventId("test/restriction");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::PLAYER);
    fn restrictions() -> Vec<rules::Restriction> {
        vec![testing::UNTAPPED.restriction(rules::always())]
    }
}

impl RestrictedRule {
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
    use crate::rules;
    use crate::testing;
    use vocabulary::rules::traits::event::Event;
    use vocabulary::rules::traits::event_args::EventArgs;

    use super::RestrictedRule;

    #[test]
    fn test_usage() {
        assert_eq!(RestrictedRule::ID, rules::EventId("test/restriction"));
        assert_eq!(
            RestrictedRule::HOLDER,
            rules::ArgRef::Arg(RestrictedRule::PLAYER)
        );
        let restrictions = RestrictedRule::restrictions();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, testing::UNTAPPED);
        assert_eq!(restrictions[0].condition, rules::Condition::True);
        assert_eq!(
            RestrictedRule::args(),
            &[RestrictedRule::ATTACKER, RestrictedRule::PLAYER,]
        );
    }
}
