use crate::events;
use crate::logic;
use crate::logic::event::Event;

pub const BY_DISCARD: logic::Condition = logic::Condition::CausedBy(events::Discard::ID);
