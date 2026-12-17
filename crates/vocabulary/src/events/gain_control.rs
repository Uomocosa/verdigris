use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 613.1b Layer 2: Control-changing effects are applied.
///
/// # See also
///
/// 110.2. A permanent’s owner is the same as the owner of the card that represents it (unless
/// it’s a token; see rule 111.2). A permanent’s controller is, by default, the player under whose
/// control it entered the battlefield. Every permanent has a controller.
///
/// 603.10d Abilities that trigger when a player loses control of an object or when a player’s
/// opponent gains control of an object from that player look back in time.
///
/// 613.5. The application of continuous effects as described by the layer system is continually
/// and automatically performed by the game. All resulting changes to an object’s characteristics
/// are instantaneous.
///
/// # Notes
///
/// `duration` is the duration of the effect that produced the change; it is not a named argument,
/// so it never reaches the history. The event is announced as `Did` when the layer pass computes a
/// controller different from the stored one (a control-changing effect starting, or ending at
/// 514.2). No `cause` is carried yet: 613.5 applies the change automatically and
/// `effects::ContinuousEffect` does not store the producing event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct GainControl {
    #[arg]
    pub object: Entity,
    #[arg]
    pub player: terms::PlayerId,
    pub duration: terms::Duration,
}

impl Event for GainControl {
    const ID: terms::EventId = terms::EventId("613.1b/gain-control");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::GainControl;

    #[test]
    fn gain_control_args_are_bound() {
        let object = Entity::PLACEHOLDER;
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = GainControl {
            object,
            player,
            duration: terms::Duration::UntilEndOfTurn,
        };
        assert_eq!(
            event.arg(GainControl::OBJECT),
            Some(logic::ArgValue::Entity(object))
        );
        assert_eq!(
            event.arg(GainControl::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(GainControl::ID, terms::EventId("613.1b/gain-control"));
        assert_eq!(GainControl::HOLDER, terms::ArgRef::Arg(GainControl::OBJECT));
        assert_eq!(
            GainControl::args(),
            &[GainControl::OBJECT, GainControl::PLAYER]
        );
    }
}
