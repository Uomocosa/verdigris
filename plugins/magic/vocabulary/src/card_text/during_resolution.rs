use crate::RESOLUTION_CAUSE;
use crate::logic;

pub const DURING_RESOLUTION: logic::Condition = logic::Condition::CausedBy(RESOLUTION_CAUSE);
