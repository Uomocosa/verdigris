use crate::players;
use bevy::prelude::Entity;

use crate::rules;
use vocabulary::rules::traits::event::Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TestStep {
    pub permanent: Entity,
    pub controller: players::PlayerId,
}

impl TestStep {
    pub const PERMANENT: rules::ArgId = rules::ArgId("permanent");
    pub const CONTROLLER: rules::ArgId = rules::ArgId("controller");
    pub(crate) fn build_from(values: &[rules::ArgValue]) -> Option<Self> {
        let [permanent, controller] = values else {
            return None;
        };
        Some(Self {
            permanent: permanent.entity()?,
            controller: controller.player()?,
        })
    }
}

#[rustfmt::skip]
impl vocabulary::rules::traits::event_args::EventArgs for TestStep {
    fn arg(&self, id: rules::ArgId) -> Option<rules::ArgValue> { self.lookup_arg(id) }
    fn args() -> &'static [rules::ArgId] { &[Self::PERMANENT, Self::CONTROLLER] }
    fn kinds() -> &'static [rules::ArgKind] { &[rules::ArgKind::Entity, rules::ArgKind::Player] }
    fn from_args(values: &[rules::ArgValue]) -> Option<Self> { Self::build_from(values) }
}

#[rustfmt::skip]
impl Event for TestStep {
    const ID: rules::EventId = rules::EventId("test/step");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::CONTROLLER);
}

impl TestStep {
    pub(crate) fn lookup_arg(&self, id: rules::ArgId) -> Option<rules::ArgValue> {
        match *id {
            "permanent" => Some(rules::ArgValue::from(self.permanent)),
            "controller" => Some(rules::ArgValue::from(self.controller)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::legality;
    use crate::rules;
    use vocabulary::rules::traits::event::Event;
    use vocabulary::rules::traits::event_args::EventArgs;

    use super::TestStep;
    use crate::players;

    #[test]
    fn test_usage() {
        use bevy::prelude::Entity;

        let permanent = Entity::PLACEHOLDER;
        let controller = players::PlayerId(Entity::from_raw_u32(1).unwrap());
        let event = TestStep {
            permanent,
            controller,
        };
        assert_eq!(
            event.arg(TestStep::PERMANENT),
            Some(rules::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(TestStep::CONTROLLER),
            Some(rules::ArgValue::Player(controller))
        );
        assert_eq!(TestStep::ID, rules::EventId("test/step"));
        assert_eq!(TestStep::HOLDER, rules::ArgRef::Arg(TestStep::CONTROLLER));
        assert!(
            legality::DatalogLegality::restrictions_for::<TestStep>().is_empty(),
            "a step with no CR restriction returns no restrictions"
        );
        assert_eq!(
            TestStep::args(),
            &[TestStep::PERMANENT, TestStep::CONTROLLER,]
        );
    }
}
