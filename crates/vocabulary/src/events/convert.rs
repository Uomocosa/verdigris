use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 701.28a To convert a permanent, turn it so that its other face is up.
///
/// This follows rules 701.27a–f, 712.9–10, and 712.18. Those rules apply to converting a
/// permanent just as they apply to transforming a permanent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Convert {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Convert {
    const ID: terms::EventId = terms::EventId("701.28/convert");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Convert;

    #[test]
    fn convert_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let event = Convert {
            permanent,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Convert::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Convert::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Convert::ID, terms::EventId("701.28/convert"));
        assert_eq!(Convert::HOLDER, terms::ArgRef::Arg(Convert::PERMANENT));
        assert_eq!(Convert::args(), &[Convert::PERMANENT, Convert::CAUSE,]);
    }
}
