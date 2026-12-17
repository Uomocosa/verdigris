use crate::logic::event::Event;
use crate::terms;
use verdigris_event_derive::EventArgs;

/// The CR 121.4 event of a player drawing from an empty library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct DrawFromEmptyLibrary {
    #[arg]
    pub player: terms::PlayerId,
}

#[rustfmt::skip]
impl Event for DrawFromEmptyLibrary {
    const ID: terms::EventId = terms::EventId("121.4/draw-from-empty-library");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::DrawFromEmptyLibrary;

    #[test]
    fn draw_from_empty_library_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = DrawFromEmptyLibrary { player };
        assert_eq!(
            event.arg(DrawFromEmptyLibrary::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(DrawFromEmptyLibrary::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            DrawFromEmptyLibrary::ID,
            terms::EventId("121.4/draw-from-empty-library")
        );
        assert_eq!(
            DrawFromEmptyLibrary::HOLDER,
            terms::ArgRef::Arg(DrawFromEmptyLibrary::PLAYER)
        );
        assert_eq!(
            DrawFromEmptyLibrary::args(),
            &[DrawFromEmptyLibrary::PLAYER]
        );
    }
}
