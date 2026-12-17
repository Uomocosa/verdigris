use crate::logic::event::Event;
use crate::terms;
use verdigris_event_derive::EventArgs;

/// The CR 106.4 event of a player losing unspent mana.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct LoseUnspentMana {
    #[arg]
    pub player: terms::PlayerId,
}

#[rustfmt::skip]
impl Event for LoseUnspentMana {
    const ID: terms::EventId = terms::EventId("106.4/lose-unspent-mana");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::LoseUnspentMana;

    #[test]
    fn lose_unspent_mana_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = LoseUnspentMana { player };
        assert_eq!(
            event.arg(LoseUnspentMana::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(LoseUnspentMana::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            LoseUnspentMana::ID,
            terms::EventId("106.4/lose-unspent-mana")
        );
        assert_eq!(
            LoseUnspentMana::HOLDER,
            terms::ArgRef::Arg(LoseUnspentMana::PLAYER)
        );
        assert_eq!(LoseUnspentMana::args(), &[LoseUnspentMana::PLAYER]);
    }
}
