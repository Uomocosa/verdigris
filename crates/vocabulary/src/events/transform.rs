use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 701.27a To transform a permanent, turn it over so that its other face is up.
///
/// Only permanents represented by double-faced tokens and double-faced cards can transform.
/// (See rule 712, “Double-Faced Cards.”)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Transform {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Transform {
    const ID: terms::EventId = terms::EventId("701.27/transform");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Transform;

    #[test]
    fn transform_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let event = Transform {
            permanent,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Transform::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Transform::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Transform::ID, terms::EventId("701.27/transform"));
        assert_eq!(Transform::HOLDER, terms::ArgRef::Arg(Transform::PERMANENT));
        assert_eq!(
            Transform::args(),
            &[Transform::PERMANENT, Transform::CAUSE,]
        );
    }
}
