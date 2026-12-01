use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Create {
    #[arg]
    pub token: Entity,
}

impl Event for Create {
    const ID: terms::EventId = terms::EventId("111.1/create");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::TOKEN);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Create;

    #[test]
    fn test_usage() {
        let token = Entity::PLACEHOLDER;
        let event = Create { token };
        assert_eq!(
            event.arg(Create::TOKEN),
            Some(logic::ArgValue::Entity(token))
        );
        assert_eq!(Create::ID, terms::EventId("111.1/create"));
        assert_eq!(Create::HOLDER, terms::ArgRef::Arg(Create::TOKEN));
        assert_eq!(Create::restrictions(), Vec::new());
        assert_eq!(Create::args(), &[Create::TOKEN,]);
    }
}
