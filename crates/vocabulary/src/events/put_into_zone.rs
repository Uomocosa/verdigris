use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 400.3. If an object would go to any library, graveyard, or hand other than its owner’s,
/// it goes to its owner’s corresponding zone.
///
/// # See also
///
/// 400.6. If an object would move from one zone to another, determine what event is moving the
/// object. If the object is moving to a public zone and its owner will be able to look at it in
/// that zone, its owner looks at it to see if it has any abilities that would affect the move. If
/// the object is moving to the battlefield, each other player who will be able to look at it in
/// that zone does so. Then any appropriate replacement effects, whether they come from that object
/// or from elsewhere, are applied to that event. If any effects or rules try to do two or more
/// contradictory or mutually exclusive things to a particular object, that object’s controller—or
/// its owner if it has no controller—chooses which effect to apply, and what that effect does.
/// (Note that multiple instances of the same thing may be mutually exclusive; for example, two
/// simultaneous “destroy” effects.) Then the event moves the object.
///
/// # See also
///
/// 110.2a If an effect instructs a player to put an object onto the battlefield, that object
/// enters the battlefield under that player’s control unless the effect states otherwise.
///
/// 610.3c An object returned to the battlefield this way returns under its owner’s control unless
/// otherwise specified.
///
/// 122.6a If an object enters the battlefield with counters on it, the effect causing the object
/// to be given counters may specify which player puts those counters on it. If the effect doesn’t
/// specify a player, the object’s controller puts those counters on it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct PutIntoZone {
    #[arg]
    pub object: Entity,
    #[arg]
    pub cause: terms::EventId,
    pub zone: terms::Zone,
    pub counters: Vec<terms::CounterAmount>,
    /// 400.7. The zone the object must be in when this move resolves.
    pub from: Option<terms::ZoneName>,
    /// 400.7j. The parts of this effect that follow the move, performed on the new object.
    pub then: Option<Box<logic::Effect>>,
}

impl Event for PutIntoZone {
    const ID: terms::EventId = terms::EventId("400.3/put-into-zone");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}
