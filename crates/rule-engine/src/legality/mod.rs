pub(crate) mod assert_datalog;
pub(crate) mod bind_event_arguments;
mod candidate;
mod datalog_legality;
pub(crate) mod holds_cache;
pub mod prelude;
pub(crate) mod relations;
mod ruleset;
pub(crate) mod translate_restrictions;
mod translation_error;
mod verdict_difference;

#[path = "__bevy_systems__/mod.rs"]
pub mod bevy_systems;

#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::enums::SourceScope;
pub use basic::resources::LegalityFailure;
pub use basic::structs::CompiledCardRules;
pub use basic::structs::FactProjector;
pub use basic::structs::TriggerBinding;
pub use basic::structs::TriggerMatch;
pub use candidate::Candidate;
pub use datalog_legality::DatalogLegality;
pub(crate) use holds_cache::HOLDS_CACHE;
pub use ruleset::Ruleset;
pub use translation_error::TranslationError;
pub use verdict_difference::VerdictDifference;
