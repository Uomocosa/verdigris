use crate::MOVE_TO_ZONE;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

#[must_use]
pub fn leave(zone: impl Into<terms::ZoneName>) -> logic::Definition<events::MoveToZone> {
    MOVE_TO_ZONE & card_text::zone_is(zone).of(events::MoveToZone::FROM)
}
