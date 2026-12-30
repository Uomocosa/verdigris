use bevy::ecs::system::SystemParam;
use bevy::prelude::{Commands, Entity, MessageWriter, ParamSet, Query};

use crate::Attempt;
use crate::Did;
use crate::actions;
use crate::cards;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use crate::zones;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentChoice {
    pub colors: Vec<terms::Color>,
    pub with: terms::CostPart,
}

#[derive(SystemParam, Clone, Copy)]
pub struct ResolutionLookups<'w, 's> {
    pub in_zone: Query<'w, 's, &'static zones::InZone>,
    pub definitions: Query<'w, 's, &'static cards::CardDefinition>,
    pub abilities: Query<'w, 's, &'static stack::AbilityOnStack>,
    pub owners: Query<'w, 's, &'static cards::Owner>,
    pub controllers: Query<'w, 's, &'static cards::Controller>,
    pub chosen_targets: Query<'w, 's, &'static stack::ChosenTarget>,
    pub all_chosen_targets: Query<'w, 's, &'static stack::ChosenTargets>,
    pub chosen_modes: Query<'w, 's, &'static stack::ChosenModes>,
    pub resolving_modes: Query<'w, 's, &'static stack::ResolvingModes>,
    pub split_casts: Query<'w, 's, &'static cards::SplitCast>,
    pub spliced_cards: Query<'w, 's, &'static stack::SplicedCards>,
    pub resolving_split: Query<'w, 's, &'static stack::ResolvingSplit>,
    pub lives: Query<'w, 's, (Entity, &'static players::Life)>,
}

#[derive(SystemParam)]
pub struct CostAnnouncer<'w> {
    pub discards: MessageWriter<'w, Attempt<events::Discard>>,
    pub sacrifices: MessageWriter<'w, Attempt<events::Sacrifice>>,
    pub zone_moves: MessageWriter<'w, Attempt<events::MoveToZone>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChosenMode {
    pub mode: usize,
    pub target: Option<Entity>,
}

pub struct ContinuingCast<'a> {
    pub spell: Entity,
    pub definition: &'a cards::CardDefinition,
    pub controller: players::PlayerId,
    pub owner: cards::Owner,
    pub has_token: bool,
    pub outcome: Option<&'a stack::CastDuringResolutionOutcome>,
    pub announced: Option<stack::CastWithAlternativeCost>,
    pub chosen_modes: Option<&'a stack::ChosenModes>,
    pub chosen_x: Option<u32>,
    pub splice_settled: bool,
    pub additional: Option<stack::CastWithAdditionalCosts>,
}

#[derive(SystemParam, Clone, Copy)]
pub struct CastLookup<'w, 's> {
    pub cast_from: Query<'w, 's, &'static stack::CastFromZone>,
    pub hand_cards: Query<
        'w,
        's,
        (
            Entity,
            &'static cards::CardDefinition,
            &'static zones::InZone,
        ),
    >,
    pub spliced: Query<'w, 's, &'static stack::SplicedCards>,
    pub additional: Query<'w, 's, &'static stack::CastWithAdditionalCosts>,
}

pub struct FirstTargetAsk<'a> {
    pub spell: Entity,
    pub definition: &'a cards::CardDefinition,
    pub controller: players::PlayerId,
    pub owner: cards::Owner,
    pub has_token: bool,
    pub outcome: Option<&'a stack::CastDuringResolutionOutcome>,
    pub target: &'a effects::Target,
    pub form: terms::CastForm,
    pub paid_alternative: stack::PaidAlternative,
    pub paid_additional: stack::PaidAdditional<'a>,
}

pub struct AfterAdditionalCosts<'a> {
    pub spell: Entity,
    pub definition: &'a cards::CardDefinition,
    pub controller: players::PlayerId,
    pub owner: cards::Owner,
    pub has_token: bool,
    pub outcome: Option<&'a stack::CastDuringResolutionOutcome>,
    pub alternative: Option<&'a stack::CastWithAlternativeCost>,
    pub additional: stack::CastWithAdditionalCosts,
    pub chosen_modes: Option<&'a stack::ChosenModes>,
    pub chosen_x: Option<u32>,
}

pub struct SpecialActionRun<
    'sets_run,
    'commands_run,
    'rejected_run,
    'did_run,
    'sets_world,
    'sets_system,
    'cost_payment_world,
    'cost_payment_system,
    'rules_world,
    'rules_system,
    'commands_world,
    'commands_system,
    'rejected_world,
    'did_world,
    E: Event,
> {
    pub sets: &'sets_run mut ParamSet<
        'sets_world,
        'sets_system,
        (
            stack::CostPayment<'cost_payment_world, 'cost_payment_system>,
            rules::Rules<'rules_world, 'rules_system>,
        ),
    >,
    pub commands: &'commands_run mut Commands<'commands_world, 'commands_system>,
    pub rejected: &'rejected_run mut MessageWriter<'rejected_world, actions::Rejected>,
    pub did: &'did_run mut MessageWriter<'did_world, Did<E>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnpaidCastCostPart {
    pub part: terms::CostPart,
    pub origin: stack::CastCostOrigin,
    pub cost: Option<(terms::KeywordId, u32)>,
}
