pub(crate) mod assert_datalog;
pub(crate) mod bind_event_arguments;
mod candidate;
mod column;
mod holders;
pub(crate) mod holds_cache;
pub(crate) mod relations;
mod ruleset;
mod solver;
pub(crate) mod translate_restrictions;
mod translation_error;
mod verdict_difference;

#[path = "__bevy_systems__/mod.rs"]
pub mod bevy_systems;

#[path = "__traits__/mod.rs"]
pub mod traits;

#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::enums::ColumnKind;
pub use basic::enums::SourceScope;
pub use basic::resources::TranslationFailures;
pub use basic::structs::Answers;
pub use basic::structs::CompiledCardRules;
pub use basic::structs::FactProjector;
pub use basic::type_aliases::CompiledRestrictions;
pub use candidate::Candidate;
pub use column::Column;
pub(crate) use holders::Holders;
pub(crate) use holds_cache::HOLDS_CACHE;
pub use ruleset::Ruleset;
pub use solver::Solver;
pub(crate) use solver::{PaidAssignments, PaidSet};
pub use translation_error::TranslationError;
pub use verdict_difference::VerdictDifference;

pub use magic_vocabulary::datalog::constants::{
    ACTIVE, ATTACKING_PLAYER, BLOCKING, CANDIDATE, CARD_TYPE, CAST_FROM, COLOR, COMMAND,
    CONTROLLER, DATALOG_STATES, EVENT_ARG, HAND, HAS, HAS_DESIGNATION, HAS_KEYWORD, HOLDS_PREFIX,
    IN_ZONE, INSTANT, LAND, LAND_PLAY_AVAILABLE, MAIN_STEP, NAME, OWNER, POSTCOMBAT_MAIN,
    PRECOMBAT_MAIN, PRIORITY, STACK_EMPTY, STEP, SUBTYPE, SUPERTYPE, VIOLATES, WAIVED, X_VAR,
    Y_VAR, YOU_CONTROL,
};
