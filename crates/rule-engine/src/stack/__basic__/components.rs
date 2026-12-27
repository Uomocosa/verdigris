use bevy::prelude::{Component, Entity};
use derive_more::Deref;

use crate::abilities;
use crate::cards;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use vocabulary::terms;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct ChosenTarget(pub Entity);

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct ChosenTargets {
    pub targets: Vec<Entity>,
}

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct SplicedCards {
    pub cards: Vec<Entity>,
    pub printed: cards::CardDefinition,
}

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct ChosenModes {
    pub entries: Vec<stack::ChosenMode>,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct ResolvingModes {
    pub next: usize,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct ResolvingSplit {
    pub next: usize,
}

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct PendingTrigger {
    pub source: Entity,
    pub controller: Option<players::PlayerId>,
    pub ability: abilities::TriggeredAbility,
    pub event_args: stack::TriggerEventArgs,
    pub looks_back: bool,
}

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct DelayedTrigger {
    pub source: Entity,
    pub controller: players::PlayerId,
    pub ability: abilities::TriggeredAbility,
    pub objects: Vec<Entity>,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastingStage {
    AwaitingVariableChoice,
    AwaitingModeChoice,
    AwaitingAlternativeCostChoice,
    AwaitingAdditionalCostChoice,
    AwaitingTargets,
    AwaitingCostChoice,
    AwaitingPaymentChoice,
    AwaitingPayment,
    AwaitingNewTargets,
    AwaitingTapOthersChoice,
    AwaitingReturnChoice,
    AwaitingMaterialsChoice,
    AwaitingAssistChoice,
    AwaitingAssistPayment,
    AwaitingPhyrexianChoice,
    AwaitingSpliceChoice,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpellCopy;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardCopy;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct AbilityOnStack {
    pub source: Entity,
    pub intervening_if: Option<rules::Condition>,
    pub effect: effects::Effect,
    pub event_args: stack::TriggerEventArgs,
    pub looks_back: bool,
    pub activation: Option<events::Activate>,
    pub pair: Option<vocabulary::terms::LinkPair>,
}

#[derive(Component, Debug, Clone, PartialEq, Eq, Default)]
pub struct UnpaidCost {
    pub mana: cards::Mana,
    pub permanent: Option<abilities::PermanentActivation>,
    pub self_cost: Option<abilities::SelfCost>,
    pub tap_others: Option<terms::TapOthers>,
    pub exile_materials: Option<terms::ExileMaterials>,
}

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct TapOthersChosen {
    pub creatures: Vec<Entity>,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct ReturnedChosen(pub Entity);

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct ExiledMaterialsChosen {
    pub objects: Vec<Entity>,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct CastFromZone(pub Entity);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct GiftPromisedTo(pub players::PlayerId);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct AssistChosen(pub players::PlayerId);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssistResolved;

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct CastWithAlternativeCost(pub terms::ActionCost);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct NormalZonePermission;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct CastDuringResolutionOutcome {
    pub card: Entity,
    pub player: players::PlayerId,
    pub cause: rules::EventId,
    pub source: Entity,
    pub cost: Option<terms::ActionCost>,
}

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct UnpaidPaymentChoices {
    pub remaining: Vec<stack::PaymentChoice>,
    pub tapped: Vec<Entity>,
}

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct UnpaidCastCostParts {
    pub parts: Vec<stack::UnpaidCastCostPart>,
    pub chosen: Vec<Entity>,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TotalCostLockedIn;
