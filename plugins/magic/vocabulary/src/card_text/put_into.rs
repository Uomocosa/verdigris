use crate::card_text;
use crate::events;
use crate::logic;
use crate::logic::event::Event;
use crate::terms;

#[must_use]
pub fn put_into(zone: impl Into<terms::ZoneName>) -> logic::Definition<events::MoveToZone> {
    events::MoveToZone::happens() & card_text::zone_is(zone).of(events::MoveToZone::TO)
}
