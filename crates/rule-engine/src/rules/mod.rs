pub use vocabulary::card_text::conditions::{
    a, active_player, always, an, card_type, cards_in_hand, cards_in_library, color, controlled_by,
    count, counters, damage, day_night_is, each, enchanted, exactly, greater_than, happened, has,
    has_keyword, has_priority, in_zone, is, land_play_available, less_than, life, main_phase,
    never, owned_by, points_to, power, speed, spell, stack_empty, step_is, subtype, supertype,
    toughness,
};
pub use vocabulary::card_text::may;
pub use vocabulary::logic::Definition;
pub use vocabulary::terms::An;
pub use vocabulary::terms::ReplacedAttempt;
pub use vocabulary::terms::ReplacementInstance;
pub use vocabulary::terms::ReplacementOutcome;
pub use vocabulary::terms::Restriction;
pub use vocabulary::terms::RuleChange;
pub use vocabulary::terms::{Amount, ArgKind, Change, EventId, Legality, ResultId, RuleId, Why};

pub use vocabulary::terms::Value;

pub use vocabulary::terms::ArgId;

pub use vocabulary::logic::Comparison;

pub use vocabulary::terms::arg_ref::{ArgRef, YOU};

pub use vocabulary::logic::ArgValue;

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

pub use vocabulary::logic::Hooked;

pub use vocabulary::terms::Statement;

pub use vocabulary::LETHAL_DAMAGE;
pub use vocabulary::terms::DefinitionId;

pub use vocabulary::logic::RestrictionId;

pub use vocabulary::terms::LandPlays;
pub use vocabulary::terms::land_plays;
pub use vocabulary::terms::{BlocksPerCreature, DrawsPerTurn};

pub use vocabulary::logic::Limit;
pub use vocabulary::logic::limit;

pub use vocabulary::terms::MaximumHandSize;
pub use vocabulary::terms::maximum_hand_size;

pub use vocabulary::logic::ComponentRef;

mod component_table;
pub use component_table::ComponentTable;

pub use vocabulary::logic::Condition;

pub use vocabulary::terms::Count;

pub use vocabulary::terms::rule_damage::Damage;

pub use vocabulary::terms::Characteristic;

pub use vocabulary::terms::CharacteristicOf;

mod rules;
pub use rules::Rules;

mod modifications_cache;
pub use modifications_cache::ModificationsCache;

pub use vocabulary::logic::ObjectsGroup;

pub use vocabulary::logic::PlayersGroup;

pub use vocabulary::logic::You;

pub use vocabulary::terms::PlayerQuantity;

pub use vocabulary::logic::Players;

pub use vocabulary::terms::PlayerQuantityOf;

pub use vocabulary::terms::Subject;

pub use vocabulary::terms::This;

mod rule_registry;
pub use rule_registry::RuleRegistry;

pub use vocabulary::terms::Target;

pub use vocabulary::terms::Then;

pub use vocabulary::logic::EventPattern;

pub use vocabulary::terms::Happened;

pub use vocabulary::terms::Window;
