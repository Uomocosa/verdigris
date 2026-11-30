pub use vocabulary::rules::An;
pub use vocabulary::rules::ReplacedAttempt;
pub use vocabulary::rules::ReplacementInstance;
pub use vocabulary::rules::RuleChange;
pub use vocabulary::rules::{
    Amount, ArgKind, Change, EventId, Legality, ResultId, RuleId, Why, may,
};
pub use vocabulary::rules::{Definition, Restriction};
pub use vocabulary::rules::{
    a, active_player, always, an, card_type, cards_in_hand, cards_in_library, cast_by, color,
    controlled_by, count, counters, damage, each, enchanted, exactly, greater_than, happened, has,
    has_keyword, has_priority, in_zone, is, land_play_available, less_than, life, main_phase,
    never, owned_by, points_to, power, spell, stack_empty, step_is, subtype, supertype, toughness,
};

pub use vocabulary::rules::Value;

pub use vocabulary::rules::ArgId;

pub use vocabulary::rules::Comparison;

pub use vocabulary::rules::{ArgRef, YOU};

pub use vocabulary::rules::ArgValue;

#[path = "__traits__/mod.rs"]
pub mod traits;

#[path = "__bevy_systems__/mod.rs"]
pub mod bevy_systems;

mod any_event;
pub use any_event::AnyEvent;

mod pending_replacement;
pub use pending_replacement::PendingReplacement;

pub use vocabulary::rules::EventTemplate;

mod hook_queue;
pub use hook_queue::HookQueue;

pub use vocabulary::rules::Hooked;

pub use vocabulary::rules::Statement;

pub use vocabulary::rules::{DefinitionId, LETHAL_DAMAGE};

pub use vocabulary::rules::RestrictionId;

pub use vocabulary::rules::LandPlays;
pub use vocabulary::rules::land_plays;
pub use vocabulary::rules::{BlocksPerCreature, DrawsPerTurn};

pub use vocabulary::rules::Limit;
pub use vocabulary::rules::limit;

pub use vocabulary::rules::MaximumHandSize;
pub use vocabulary::rules::maximum_hand_size;

pub use vocabulary::rules::ComponentRef;

pub use vocabulary::rules::Condition;

pub use vocabulary::rules::Count;

pub use vocabulary::rules::Damage;

pub use vocabulary::rules::{COMBAT_DAMAGE, DAMAGE, DamageFilter};

pub use vocabulary::rules::Characteristic;

pub use vocabulary::rules::CharacteristicOf;

mod rules;
pub use rules::Rules;

pub use vocabulary::rules::Each;

pub use vocabulary::rules::You;

pub use vocabulary::rules::PlayerQuantity;

pub use vocabulary::rules::Players;

pub use vocabulary::rules::PlayerQuantityOf;

pub use vocabulary::rules::Subject;

pub use vocabulary::rules::This;

mod rule_registry;
pub use rule_registry::RuleRegistry;

pub use vocabulary::rules::Target;

pub use vocabulary::rules::Then;

pub use vocabulary::rules::EventPattern;

pub use vocabulary::rules::Happened;

pub use vocabulary::rules::Window;
