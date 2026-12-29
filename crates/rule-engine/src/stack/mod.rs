#[path = "__basic__/mod.rs"]
mod basic;

pub use basic::ability_on_stack::AbilityOnStack;
pub use basic::cast_with_additional_costs::CastWithAdditionalCosts;
pub use basic::chosen_x::ChosenX;
pub use basic::colors_of_mana_spent::ColorsOfManaSpent;
pub use basic::components::{
    AssistChosen, AssistResolved, AwaitingHybridColor, CardCopy, CastDuringResolutionOutcome,
    CastFromZone, CastWithAlternativeCost, CastingStage, ChosenModes, ChosenTarget, ChosenTargets,
    DelayedTrigger, ExiledMaterialsChosen, GiftPromisedTo, NormalZonePermission, PendingTrigger,
    ResolvingModes, ResolvingSplit, ReturnedChosen, SpellCopy, SplicedCards, TapOthersChosen,
    TargetsChecked, TotalCostLockedIn, UnpaidCastCostParts, UnpaidCost, UnpaidPaymentChoices,
};
pub use basic::entering_choices_made::{EnteringChoicesMade, EnteringChoicesMadeItem};
pub use basic::enums::{CastCostOrigin, PendingTopKind};
pub use basic::free_cast::FreeCast;
pub use basic::messages::Resolution;
pub use basic::paid::Paid;
pub use basic::paid_additional::PaidAdditional;
pub use basic::paid_alternative::PaidAlternative;
pub use basic::pending_free_cast::PendingFreeCast;
pub use basic::pending_top_card::PendingTopCard;
pub use basic::phyrexian_life_announced::PhyrexianLifeAnnounced;
pub use basic::phyrexian_life_paid::PhyrexianLifePaid;
pub use basic::resources::{PendingFreeCasts, PendingTopCards, ResolutionPayment};
pub use basic::structs::{
    AfterAdditionalCosts, CastLookup, ChosenMode, ContinuingCast, CostAnnouncer, FirstTargetAsk,
    PaymentChoice, ResolutionLookups, SpecialActionRun, UnpaidCastCostPart,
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
