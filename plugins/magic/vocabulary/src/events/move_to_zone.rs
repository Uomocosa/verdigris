use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// 400.6. If an object would move from one zone to another, determine what event is moving the
/// object.
///
/// If the object is moving to a public zone and its owner will be able to look at it in that zone,
/// its owner looks at it to see if it has any abilities that would affect the move. If the object
/// is moving to the battlefield, each other player who will be able to look at it in that zone does
/// so. Then any appropriate replacement effects, whether they come from that object or from
/// elsewhere, are applied to that event. If any effects or rules try to do two or more
/// contradictory or mutually exclusive things to a particular object, that object’s controller—or
/// its owner if it has no controller—chooses which effect to apply, and what that effect does.
/// (Note that multiple instances of the same thing may be mutually exclusive; for example, two
/// simultaneous “destroy” effects.) Then the event moves the object.
///
/// # See also
///
/// 400.1. A zone is a place where objects can be during a game. There are normally seven zones:
/// library, hand, battlefield, graveyard, stack, exile, and command. Some older cards also use the
/// ante zone. Each player has their own library, hand, and graveyard. The other zones are shared
/// by all players.
///
/// 400.3. If an object would go to any library, graveyard, or hand other than its owner’s,
/// it goes to its owner’s corresponding zone.
///
/// 404.1. A player’s graveyard is their discard pile. Any object that’s countered, discarded,
/// destroyed, or sacrificed is put on top of its owner’s graveyard, as is any instant or sorcery
/// spell that’s finished resolving. Each player’s graveyard starts out empty.
///
/// 701.8a To destroy a permanent, move it from the battlefield to its owner’s graveyard.
///
/// 701.13a To exile an object, move it to the exile zone from wherever it is. See rule 406,
/// “Exile.”
///
/// 110.2a If an effect instructs a player to put an object onto the battlefield, that object
/// enters the battlefield under that player’s control unless the effect states otherwise.
///
/// 610.3c An object returned to the battlefield this way returns under its owner’s control unless
/// otherwise specified.
///
/// 122.6a If an object enters the battlefield with counters on it, the effect causing the object to
/// be given counters may specify which player puts those counters on it. If the effect doesn’t
/// specify a player, the object’s controller puts those counters on it.
///
/// # Notes
///
/// 614.1c: “enters with . . .” carries an amount, but only a `Fixed` amount is applied when this
/// move is performed: `FromArg`, `Characteristic` and `Count` resolve to 0, so “enters with that
/// many” (for example X) needs `Rules::answer` at move time.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct MoveToZone {
    #[arg]
    pub object: Entity,
    /// 400.1/400.6. The destination zone entity, after 400.3 decides the actual zone; the event's
    /// second role, because the event moves the object to it.
    #[arg]
    pub to: Entity,
    /// None when 111.1 / 103.6a create the object there (400.7, no prior zone).
    #[arg]
    pub from: Option<Entity>,
    #[arg]
    pub cause: terms::EventId,
    /// 122.6/614.1c counters already belonging to the move (effect instruction or Modify).
    pub counters: Vec<terms::CounterAmount>,
    /// "enters tapped" (614.1c); 110.5b makes an entering permanent untapped by default.
    pub is_entering_tapped: bool,
    /// 712.13/712.14a: which printed face enters when the destination is the battlefield.
    /// `None` is the default: the face that was up on the stack for a resolving spell
    /// (712.13), the front face from any other zone (712.14). Like `is_entering_tapped`,
    /// this is the move's own instruction (614.1c), not a role other rules ask about.
    pub enters_face: Option<terms::Face>,
    /// 401.4: “on top of” or “on the bottom of” a library, when this move is the put into a
    /// library. `None` is a plain move, which appends the object at the end of its new zone
    /// (the bottom of a library). Like `is_entering_tapped`, this is the move's own
    /// instruction, not a role other rules ask about.
    pub library_position: Option<terms::LibraryPosition>,
    /// The parts of this effect that follow the move, performed on the new object (400.7j).
    pub then: Option<Box<logic::Effect>>,
    /// 607.2a: for an exile done by a linked pair's ability, the object and pair that exiled the
    /// card. The new exile-zone object records it (`ExileLink`), so the second ability can find
    /// it.
    pub exiled_by: Option<terms::ExileLink>,
}

impl MoveToZone {
    /// 400.7e: "Abilities that trigger when an object moves from one zone to another can find
    /// the new object that it became in the zone it moved to when the ability triggered, if
    /// that zone is a public zone." The subject of an enters-the-battlefield trigger.
    pub const NEW_OBJECT: terms::ArgRef = terms::ArgRef::NewObjectIn {
        object: Self::OBJECT,
        zone: Self::TO,
    };
}

impl Event for MoveToZone {
    const ID: terms::EventId = terms::EventId("400.6/move-to-zone");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);

    fn modified(&self, modification: &terms::EnteringModification) -> Option<Self> {
        match modification {
            terms::EnteringModification::EntersTapped => Some(Self {
                is_entering_tapped: true,
                ..self.clone()
            }),
            terms::EnteringModification::EntersFace(face) => Some(Self {
                enters_face: Some(*face),
                ..self.clone()
            }),
            terms::EnteringModification::EntersWithCounters(amount) => Some(Self {
                counters: self.counters.iter().chain([amount]).cloned().collect(),
                ..self.clone()
            }),
            terms::EnteringModification::InsteadEntersWithCounters(amount) => {
                self.instead_enters_with_counters(amount)
            }
            terms::EnteringModification::Optional { modification, .. } => {
                self.modified(modification)
            }
            terms::EnteringModification::AsEnters { .. } => None,
            terms::EnteringModification::Declined(otherwise) => {
                Some(self.with_follow_up_after_move(otherwise.clone()))
            }
            terms::EnteringModification::FollowUp(effect) => {
                Some(self.with_follow_up_after_move(Some(effect.clone())))
            }
        }
    }

    #[rustfmt::skip]
    fn entering_counters(&self) -> Vec<terms::CounterAmount> {
        self.counters.clone()
    }

    #[rustfmt::skip]
    fn with_entering_counters(&self, counters: Vec<terms::CounterAmount>) -> Option<Self> { Some(self.with_counters_replaced(counters)) }
}

#[atomic_delegates]
impl MoveToZone {
    /// 400.7j: append the declined branch's effect after the instruction's own follow-up.
    pub(crate) fn with_follow_up_after_move(&self, next: Option<Box<logic::Effect>>) -> Self {}

    pub(crate) fn with_counters_replaced(&self, counters: Vec<terms::CounterAmount>) -> Self {}

    pub(crate) fn instead_enters_with_counters(
        &self,
        amount: &terms::CounterAmount,
    ) -> Option<Self> {
    }
}

#[rustfmt::skip]
impl MoveToZoneRoles {
    /// The object that moved gains the ability (611.2a).
    pub fn gain(self, ability: impl Into<logic::Ability>) -> logic::Lasting {
        terms::ArgRef::from(self).gain(ability)
    }

    /// The object that moved is cast during resolution paying `cost` (702.35a madness).
    #[must_use]
    pub fn cast_for(self, cost: logic::Mana) -> logic::Effect {
        terms::ArgRef::from(self).cast_for(cost)
    }
}

#[rustfmt::skip]
impl From<MoveToZoneRoles> for terms::ArgRef {
    fn from(_: MoveToZoneRoles) -> Self {
        MoveToZone::NEW_OBJECT
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::MoveToZone;

    #[test]
    fn move_to_zone_args_are_bound() {
        let object = Entity::PLACEHOLDER;
        let from = Entity::PLACEHOLDER;
        let to = Entity::PLACEHOLDER;
        let event = MoveToZone {
            exiled_by: None,
            object,
            from: Some(from),
            to,
            cause: terms::EventId("608.2/resolve"),
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
        };
        assert_eq!(
            event.arg(MoveToZone::OBJECT),
            Some(logic::ArgValue::Entity(object))
        );
        assert_eq!(
            event.arg(MoveToZone::FROM),
            Some(logic::ArgValue::Entity(from))
        );
        assert_eq!(
            MoveToZone {
                from: None,
                ..event.clone()
            }
            .arg(MoveToZone::FROM),
            None,
            "400.7: an object created in a zone has no prior zone"
        );
        assert_eq!(event.arg(MoveToZone::TO), Some(logic::ArgValue::Entity(to)));
        assert_eq!(
            event.arg(MoveToZone::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(MoveToZone::ID, terms::EventId("400.6/move-to-zone"));
        assert_eq!(MoveToZone::HOLDER, terms::ArgRef::Arg(MoveToZone::OBJECT));
        assert_eq!(
            MoveToZone::args(),
            &[
                MoveToZone::OBJECT,
                MoveToZone::TO,
                MoveToZone::FROM,
                MoveToZone::CAUSE,
            ]
        );
    }
}
