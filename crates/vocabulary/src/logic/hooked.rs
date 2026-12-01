use crate::logic;
use crate::logic::hook_event::HookEvent;
use crate::terms;

/// A hook event together with the player it applies to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Hooked<E: HookEvent> {
    pub hook: E,
    pub player: terms::PlayerId,
}

#[rustfmt::skip]
impl<E: HookEvent> logic::event_args::EventArgs for Hooked<E> {
    fn arg(&self, id: terms::ArgId) -> Option<logic::ArgValue> { self.arg_value(id) }
    fn args() -> &'static [terms::ArgId] { &[Self::CARD, Self::PLAYER] }
}

#[rustfmt::skip]
impl<E: HookEvent> Hooked<E> {
    pub const CARD: terms::ArgId = terms::ArgId("card");
    pub const PLAYER: terms::ArgId = terms::ArgId("player");
}

#[rustfmt::skip]
impl<E: HookEvent> logic::event::Event for Hooked<E> {
    const ID: terms::EventId = E::ID;
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::CARD);
    fn restrictions() -> Vec<terms::Restriction> { E::restrictions() }
}

impl<E: HookEvent> Hooked<E> {
    pub(crate) fn arg_value(&self, id: terms::ArgId) -> Option<logic::ArgValue> {
        if id == Self::CARD {
            Some(logic::ArgValue::from(self.hook.card()))
        } else if id == Self::PLAYER {
            Some(logic::ArgValue::Player(self.player))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::logic::hook_event::HookEvent;
    use crate::terms;

    use bevy::prelude::Entity;

    use crate::events;

    use super::Hooked;

    #[test]
    fn test_usage() {
        let card = terms::CardId(Entity::PLACEHOLDER);
        let player = terms::PlayerId(Entity::from_raw_u32(1).unwrap());
        let hooked = Hooked {
            hook: events::OpeningHandAction { card },
            player,
        };
        assert_eq!(
            hooked.arg(Hooked::<events::OpeningHandAction>::CARD),
            Some(logic::ArgValue::Entity(*card))
        );
        assert_eq!(
            hooked.arg(Hooked::<events::OpeningHandAction>::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            hooked.arg(Hooked::<events::OpeningHandAction>::CARD),
            Some(logic::ArgValue::Entity(*card))
        );
        assert_eq!(
            hooked.arg(Hooked::<events::OpeningHandAction>::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            Hooked::<events::OpeningHandAction>::args(),
            &[
                Hooked::<events::OpeningHandAction>::CARD,
                Hooked::<events::OpeningHandAction>::PLAYER,
            ]
        );
        assert_eq!(
            Hooked::<events::OpeningHandAction>::ID,
            terms::EventId("103.6/opening-hand-action")
        );
        assert_eq!(
            Hooked::<events::OpeningHandAction>::HOLDER,
            terms::ArgRef::Arg(Hooked::<events::OpeningHandAction>::CARD)
        );
        assert_eq!(
            Hooked::<events::OpeningHandAction>::restrictions(),
            events::OpeningHandAction::restrictions()
        );
    }
}
