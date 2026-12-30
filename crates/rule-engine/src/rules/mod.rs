pub use magic_vocabulary::card_text::conditions::{
    a, active_player, always, an, cards_in_hand, cards_in_library, count, counters, damage,
    day_night_is, each, exactly, greater_than, happened, has, has_keyword, has_priority, is,
    land_play_available, less_than, life, main_phase, never, points_to, power, speed, stack_empty,
    step_is, toughness,
};
pub use magic_vocabulary::card_text::may;
pub use magic_vocabulary::logic::Definition;
pub use magic_vocabulary::terms::An;
pub use magic_vocabulary::terms::ReplacedAttempt;
pub use magic_vocabulary::terms::ReplacementInstance;
pub use magic_vocabulary::terms::ReplacementOutcome;
pub use magic_vocabulary::terms::Restriction;
pub use magic_vocabulary::terms::RuleChange;
pub use magic_vocabulary::terms::{
    Amount, ArgKind, Change, EventId, Legality, ResultId, RuleId, Why,
};

pub use magic_vocabulary::terms::Value;

pub use magic_vocabulary::terms::ArgId;

pub use magic_vocabulary::logic::Comparison;

pub use magic_vocabulary::card_text::in_zone;

pub use magic_vocabulary::terms::arg_ref::ArgRef;

pub use magic_vocabulary::{ANY, OPPONENT, YOU};

pub use magic_vocabulary::logic::ArgValue;

#[path = "__traits__/mod.rs"]
pub mod traits;

#[path = "__bevy_systems__/mod.rs"]
pub mod bevy_systems;

#[path = "__basic__/mod.rs"]
mod basic;
pub use basic::constants::MAX_SETTLE_PASSES;

pub mod prelude;

mod any_event;
pub use any_event::AnyEvent;

mod effect_context;
pub use effect_context::EffectContext;

mod effect_output;
pub use effect_output::EffectOutput;

mod follow_up;
pub use follow_up::FollowUp;

mod effect_performer;
pub use effect_performer::EffectPerformer;

mod named_subject;
pub use named_subject::NamedSubject;

mod pending_replacement;
pub use basic::structs::ComponentTableEntry;
pub use basic::structs::FunctioningStaticChange;
pub use basic::structs::PendingEntering;
pub use basic::structs::SpecialActionMove;
pub use basic::structs::SpecialActionRestrictions;
pub use basic::type_aliases::{ComponentTargets, HasComponent};
pub use pending_replacement::PendingReplacement;

mod replacement_state;
pub use replacement_state::ReplacementState;

mod hook_queue;
pub use hook_queue::HookQueue;

mod game_rng;
pub use game_rng::GameRng;

pub use magic_vocabulary::logic::Hooked;

pub use magic_vocabulary::terms::Statement;

pub use magic_vocabulary::LETHAL_DAMAGE;
pub use magic_vocabulary::terms::DefinitionId;

pub use magic_vocabulary::logic::RestrictionId;

pub use magic_vocabulary::terms::LandPlays;
pub use magic_vocabulary::terms::land_plays;
pub use magic_vocabulary::terms::{BlocksPerCreature, DrawsPerTurn};

pub use magic_vocabulary::logic::Limit;
pub use magic_vocabulary::logic::limit;

pub use magic_vocabulary::terms::MaximumHandSize;
pub use magic_vocabulary::terms::maximum_hand_size;

pub use magic_vocabulary::logic::ComponentRef;

mod component_table;
pub use component_table::ComponentTable;

pub use magic_vocabulary::logic::Condition;

pub use magic_vocabulary::terms::Count;

pub use magic_vocabulary::terms::rule_damage::Damage;

pub use magic_vocabulary::terms::Characteristic;

pub use magic_vocabulary::terms::CharacteristicOf;

mod rules;
pub use rules::Rules;

mod modifications_cache;
pub use modifications_cache::ModificationsCache;

pub use magic_vocabulary::logic::ObjectsGroup;

pub use magic_vocabulary::logic::PlayersGroup;

pub use magic_vocabulary::logic::You;

pub use magic_vocabulary::terms::PlayerQuantity;

pub use magic_vocabulary::logic::Players;

pub use magic_vocabulary::terms::PlayerQuantityOf;

pub use magic_vocabulary::terms::Subject;

pub use magic_vocabulary::terms::This;

mod rule_registry;
pub use rule_registry::RuleRegistry;

pub use magic_vocabulary::terms::Target;

pub use magic_vocabulary::terms::Then;

pub use magic_vocabulary::logic::EventPattern;

pub use magic_vocabulary::terms::Happened;

pub use magic_vocabulary::terms::Window;
