use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 121.1 draw game action.
///
/// An `Attempt` announces the draw; the `Did` carries the card the draw actually drew in
/// `drawn` (empty while only announced, one card per individual draw).
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct Draw {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub amount: u32,
    #[arg]
    pub cause: terms::EventId,
    /// 121.1: the card this draw put into its player's hand. Empty on the announced draw;
    /// filled on the performed one.
    #[arg]
    pub drawn: Vec<Entity>,
}

impl Event for Draw {
    const ID: terms::EventId = terms::EventId("121.1/draw");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);

    fn individual_events(&self) -> Vec<Self> {
        let mut individuals = Vec::new();
        for _ in 0..self.amount {
            individuals.push(Self {
                amount: 1,
                ..self.clone()
            });
        }
        individuals
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Draw;

    #[test]
    fn draw_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let drawn_card = Entity::from_raw_u32(2).unwrap();
        let event = Draw {
            player,
            amount: 2,
            cause: terms::EventId("608.2/resolve"),
            drawn: vec![drawn_card],
        };
        assert_eq!(
            event.arg(Draw::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Draw::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Draw::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(
            event.arg(Draw::DRAWN),
            Some(logic::ArgValue::Entities(vec![drawn_card]))
        );
        assert_eq!(Draw::ID, terms::EventId("121.1/draw"));
        assert_eq!(Draw::HOLDER, terms::ArgRef::Arg(Draw::PLAYER));
        assert_eq!(
            Draw::args(),
            &[Draw::PLAYER, Draw::AMOUNT, Draw::CAUSE, Draw::DRAWN,]
        );
    }
}
