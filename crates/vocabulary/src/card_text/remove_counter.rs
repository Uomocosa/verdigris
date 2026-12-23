use crate::events;
use crate::logic;
use crate::logic::event::Event;
use crate::terms;

#[must_use]
pub fn remove_counter(kind: terms::CounterId) -> logic::Definition<events::RemoveCounters> {
    logic::Definition::from(logic::Condition::EventIs(
        events::RemoveCounters::ID,
        events::RemoveCounters::HOLDER,
    )) & events::RemoveCounters::KIND.is_counter(kind)
}
