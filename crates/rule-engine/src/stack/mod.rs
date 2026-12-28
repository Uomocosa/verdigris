#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::cast_with_additional_costs::CastWithAdditionalCosts;
pub use basic::chosen_x::ChosenX;
pub use basic::colors_of_mana_spent::ColorsOfManaSpent;
pub use basic::components::{
    AbilityOnStack, AssistChosen, AssistResolved, CardCopy, CastDuringResolutionOutcome,
    CastFromZone, CastWithAlternativeCost, CastingStage, ChosenModes, ChosenTarget, ChosenTargets,
    DelayedTrigger, ExiledMaterialsChosen, GiftPromisedTo, NormalZonePermission, PendingTrigger,
    ResolvingModes, ResolvingSplit, ReturnedChosen, SpellCopy, SplicedCards, TapOthersChosen,
    TotalCostLockedIn, UnpaidCastCostParts, UnpaidCost, UnpaidPaymentChoices,
};
pub use basic::entering_choices_made::{EnteringChoicesMade, EnteringChoicesMadeItem};
pub use basic::enums::{CastCostOrigin, PaymentChoice};
pub use basic::free_cast::FreeCast;
pub use basic::messages::Resolution;
pub use basic::paid::Paid;
pub use basic::paid_additional::PaidAdditional;
pub use basic::paid_alternative::PaidAlternative;
pub use basic::pending_exile_from_top::PendingExileFromTop;
pub use basic::pending_free_cast::PendingFreeCast;
pub use basic::pending_reveal_top::PendingRevealTop;
pub use basic::phyrexian_life_announced::PhyrexianLifeAnnounced;
pub use basic::phyrexian_life_paid::PhyrexianLifePaid;
pub use basic::resources::{
    PendingExilesFromTop, PendingFreeCasts, PendingRevealsFromTop, ResolutionPayment,
};
pub use basic::structs::{
    AfterAdditionalCosts, CastLookup, ChosenMode, ContinuingCast, CostAnnouncer, FirstTargetAsk,
    ResolutionLookups, UnpaidCastCostPart,
};

mod cost_payment;
pub use cost_payment::CostPayment;

mod trigger_event_args;
pub use trigger_event_args::TriggerEventArgs;

mod resolution_may_state;
pub use resolution_may_state::ResolutionMayState;
mod trigger_queue;
pub use trigger_queue::TriggerQueue;

mod targeting;
pub use targeting::Targeting;
