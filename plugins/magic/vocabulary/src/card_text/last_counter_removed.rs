use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

#[must_use]
pub fn last_counter_removed(kind: terms::CounterId) -> logic::Definition<events::RemoveCounters> {
    card_text::remove_counter(kind)
        & card_text::counters(kind).of(events::RemoveCounters::RECIPIENT).is(card_text::exactly(0))
}
