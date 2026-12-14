#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::components::{
    AbilityOnStack, CastFromZone, CastWithAlternativeCost, CastingStage, ChosenTarget,
    DelayedTrigger, PendingTrigger, TotalCostLockedIn, UnpaidCost,
};
pub use basic::messages::Resolution;
pub use basic::resources::{ResolutionMayState, ResolutionPayment};
pub use basic::structs::ResolutionLookups;

mod trigger_event_args;
pub use trigger_event_args::TriggerEventArgs;

mod trigger_queue;
pub use trigger_queue::TriggerQueue;

mod targeting;
pub use targeting::Targeting;
