use crate::logic;
use crate::terms;

/// The named arguments carried by a game event.
pub trait EventArgs {
    /// The words "you" and "your" on an object refer to the object's controller, its would-be
    /// controller (if a player is attempting to play, cast, or activate it), or its owner. (CR
    /// 109.5)
    const WOULD_BE_CONTROLLER: Option<terms::ArgId> = None;

    fn arg(&self, id: terms::ArgId) -> Option<logic::ArgValue>;
    /// 607.1: the linked pair the event's cause belongs to, when a view carries one
    /// (`EventWithSource`). `None` for a plain event.
    #[must_use]
    fn link_pair(&self) -> Option<terms::LinkPair> {
        None
    }
    fn args() -> &'static [terms::ArgId];
    #[must_use]
    fn kinds() -> &'static [terms::ArgKind] {
        &[]
    }
    #[must_use]
    fn from_args(values: &[logic::ArgValue]) -> Option<Self>
    where
        Self: Sized,
    {
        let _ = values;
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use crate::events;

    #[test]
    fn test_usage() {
        let blocker = events::DeclareBlocker {
            blocker: Entity::from_raw_u32(1).unwrap(),
            attacker: Entity::PLACEHOLDER,
            player: terms::PlayerId(Entity::PLACEHOLDER),
        };
        assert_eq!(
            blocker.arg(events::DeclareBlocker::BLOCKER),
            Some(logic::ArgValue::Entity(blocker.blocker))
        );
        assert_eq!(
            events::DeclareBlocker::args(),
            &[
                events::DeclareBlocker::BLOCKER,
                events::DeclareBlocker::ATTACKER,
                events::DeclareBlocker::PLAYER,
            ]
        );
        let spell = Entity::from_raw_u32(1).unwrap();
        let caster = terms::PlayerId(Entity::from_raw_u32(2).unwrap());
        assert_eq!(
            events::Cast::kinds(),
            &[terms::ArgKind::Entity, terms::ArgKind::Player]
        );
        assert_eq!(
            events::Cast::from_args(&[
                logic::ArgValue::Entity(spell),
                logic::ArgValue::Player(caster),
            ]),
            Some(events::Cast { spell, caster })
        );
        assert_eq!(
            events::Cast::from_args(&[logic::ArgValue::Entity(spell)]),
            None
        );
        assert_eq!(
            events::Cast::from_args(
                &[logic::ArgValue::Amount(1), logic::ArgValue::Player(caster),]
            ),
            None
        );
    }
}
