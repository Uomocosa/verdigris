use std::collections::HashMap;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use frogmyr::CmpOp;
use frogmyr::Facts;
use frogmyr::Literal;
use frogmyr::Program;
use frogmyr::Rel;
use frogmyr::Value;

use crate::abilities;
use crate::actions;
use crate::cards;
use crate::effects;
use crate::events;
use crate::legality;
use crate::players;
use crate::rules;
use crate::turns;
use crate::zones;

#[derive(Debug, Clone, Copy)]
pub struct DatalogLegality;

#[atomic_delegates]
impl DatalogLegality {
    #[must_use]
    pub fn project_facts(answers: &rules::Rules, viewer: players::PlayerId) -> Facts {}
    #[must_use]
    pub fn project_facts_with_blocking(
        answers: &rules::Rules,
        viewer: players::PlayerId,
        assignments: &[actions::BlockAssignment],
    ) -> Facts {
    }
    #[must_use]
    pub fn build_program<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
    ) -> Result<Program, legality::TranslationError> {
    }
    pub fn legality<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
        viewer: players::PlayerId,
    ) -> Result<Option<rules::Legality>, legality::TranslationError> {
    }
    pub fn legality_with_proposal<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
        viewer: players::PlayerId,
        assignments: &[actions::BlockAssignment],
    ) -> Result<Option<rules::Legality>, legality::TranslationError> {
    }
    #[must_use]
    pub fn legal_actions(
        answers: &rules::Rules,
        viewer: players::PlayerId,
    ) -> Result<actions::LegalActions, legality::TranslationError> {
    }
    pub fn pick_candidates(
        answers: &rules::Rules,
        pick: &actions::PickChoice,
        viewer: players::PlayerId,
    ) -> Result<Vec<(Entity, rules::Legality)>, legality::TranslationError> {
    }
    pub fn cost_changes(
        answers: &rules::Rules,
        spell: Entity,
    ) -> Result<Vec<(Entity, usize, u32)>, legality::TranslationError> {
    }
    pub fn match_cast_triggers(
        answers: &rules::Rules,
        event: &events::Cast,
    ) -> Result<Vec<legality::TriggerMatch>, legality::TranslationError> {
    }
    pub fn match_attack_triggers(
        answers: &rules::Rules,
        event: &events::Attack,
    ) -> Result<Vec<legality::TriggerMatch>, legality::TranslationError> {
    }
    #[must_use]
    pub fn total_mana_cost(
        base: cards::Cost,
        increases: &[cards::Cost],
        reductions: &[cards::Cost],
    ) -> cards::Cost {
    }
    pub fn compare_rule_sets<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
        viewer: players::PlayerId,
        expected: Vec<frogmyr::Rule>,
        actual: Vec<frogmyr::Rule>,
    ) -> Result<(), legality::VerdictDifference> {
    }
}

#[atomic_delegates]
impl DatalogLegality {
    pub(crate) fn push_three_term_actions(
        answers: &rules::Rules,
        viewer: players::PlayerId,
        derived: &frogmyr::Facts,
        active: bool,
        step: turns::Step,
        legal: &mut actions::LegalActions,
    ) {
    }
    pub(crate) fn push_activate_actions(
        answers: &rules::Rules,
        viewer: players::PlayerId,
        legal: &mut actions::LegalActions,
    ) -> Result<(), legality::TranslationError> {
    }
    pub(crate) fn add_untranslated_only_if_violation(
        answers: &rules::Rules,
        facts: &mut frogmyr::Facts,
        card: Entity,
        player: players::PlayerId,
        activate: &events::Activate,
        ability_index: u32,
        only_if: Option<&rules::Condition>,
    ) {
    }
    pub(crate) fn translate_player_value_condition(
        condition: &rules::Condition,
        quantity: rules::PlayerQuantity,
        comparison: &rules::Comparison,
        subject: &'static str,
    ) -> Result<Vec<Literal>, legality::TranslationError> {
    }
    pub(crate) fn legality_or_illegal<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
        viewer: players::PlayerId,
        failure: &mut legality::LegalityFailure,
    ) -> Option<rules::Legality> {
    }
    pub(crate) fn legality_or_illegal_with_proposal<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
        viewer: players::PlayerId,
        failure: &mut legality::LegalityFailure,
        assignments: &[actions::BlockAssignment],
    ) -> Option<rules::Legality> {
    }
    #[must_use]
    pub(crate) fn build_all_program(
        answers: &rules::Rules,
    ) -> Result<frogmyr::Program, legality::TranslationError> {
    }
    #[must_use]
    pub(crate) fn candidate_legality(
        derived: &Facts,
        symbol: &'static str,
        card: Value,
        holder: Value,
        restriction_ids: Vec<rules::RestrictionId>,
        performs: bool,
    ) -> rules::Legality {
    }
    #[must_use]
    pub(crate) fn candidate_restriction_ids<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
    ) -> (Vec<rules::RestrictionId>, bool) {
    }
    #[must_use]
    pub(crate) fn controls_creature(
        answers: &rules::Rules,
        entity: Entity,
        viewer: players::PlayerId,
    ) -> bool {
    }
    #[must_use]
    pub(crate) fn visible_entities(
        answers: &rules::Rules,
        viewer: players::PlayerId,
    ) -> Vec<Entity> {
    }
    pub(crate) fn entity_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        entity: bevy::prelude::Entity,
    ) {
    }
    pub(crate) fn has_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {}
    pub(crate) fn activation_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {}
    pub(crate) fn counter_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {}
    pub(crate) fn blocking_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {}
    #[must_use]
    pub(crate) fn event_reasons<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        derived: &frogmyr::Facts,
        candidate: u64,
        source: u64,
        event: &E,
    ) -> Vec<rules::Why> {
    }
    pub(crate) fn extend_activation_program<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        program: &mut frogmyr::Program,
        event: &E,
    ) -> Option<Value> {
    }
    pub(crate) fn activation_only_if_rules<E: vocabulary::logic::event::Event>(
        condition: &rules::Condition,
        event: &E,
        next_hold: &mut usize,
    ) -> Result<Vec<frogmyr::Rule>, legality::TranslationError> {
    }
    #[must_use]
    pub(crate) fn candidate_for<E: vocabulary::logic::event::Event>() -> frogmyr::Rule {}
    #[must_use]
    pub(crate) fn bind_legality_shape(condition: &rules::Condition) -> rules::Condition {}
    pub(crate) fn compile_card<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        source: bevy::prelude::Entity,
    ) -> Result<legality::CompiledCardRules, legality::TranslationError> {
    }
    pub(crate) fn compile_card_restrictions<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        source: bevy::prelude::Entity,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        candidate: &frogmyr::Atom,
        compiled: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
        inputs: &mut Vec<(rules::Target, rules::Change)>,
        restriction_ids: &mut Vec<rules::RestrictionId>,
    ) -> Result<(), legality::TranslationError> {
    }
    pub(crate) fn compile_card_waivers<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        source: bevy::prelude::Entity,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        candidate: &frogmyr::Atom,
        restriction_ids: Vec<rules::RestrictionId>,
        compiled: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
        inputs: &mut Vec<(rules::Target, rules::Change)>,
    ) -> Result<(), legality::TranslationError> {
    }
    pub(crate) fn compile_card_cost_changes(
        answers: &rules::Rules,
        source: bevy::prelude::Entity,
    ) -> Result<Vec<frogmyr::Rule>, legality::TranslationError> {
    }
    pub(crate) fn compile_cost_change_entry(
        answers: &rules::Rules,
        source: bevy::prelude::Entity,
        ordinal: usize,
        entry: &effects::Modification,
    ) -> Result<Vec<frogmyr::Rule>, legality::TranslationError> {
    }
    pub(crate) fn cost_change_count_branches(
        answers: &rules::Rules,
        change: &rules::Change,
        source: bevy::prelude::Entity,
    ) -> Result<Option<Vec<Vec<frogmyr::Atom>>>, legality::TranslationError> {
    }

    #[must_use]
    pub(crate) fn ordered_cost_changes(
        definition: &cards::CardDefinition,
    ) -> Vec<effects::Modification> {
    }
    #[must_use]
    pub(crate) fn source_scope(
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        change_holder: &rules::ArgRef,
    ) -> Option<legality::SourceScope> {
    }
    pub(crate) fn scope_rule(
        rule: &mut frogmyr::Rule,
        scope: legality::SourceScope,
        source: bevy::prelude::Entity,
    ) {
    }
    pub(crate) fn turn_facts(answers: &rules::Rules, facts: &mut Facts) {}
    pub(crate) fn history_facts(
        answers: &rules::Rules,
        viewer: players::PlayerId,
        facts: &mut Facts,
    ) {
    }
    pub(crate) fn history_views(
        grouped: &std::collections::BTreeMap<
            (u32, u32, &str),
            std::collections::BTreeMap<&str, Value>,
        >,
        facts: &mut Facts,
    ) {
    }
    pub(crate) fn burial_facts(
        answers: &rules::Rules,
        viewer: players::PlayerId,
        facts: &mut Facts,
    ) {
    }
    pub(crate) fn stack_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        players_in_game: &[players::PlayerId],
    ) {
    }
    pub(crate) fn pair_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        card: bevy::prelude::Entity,
        player: players::PlayerId,
    ) {
    }
    pub(crate) fn registry_base<E: vocabulary::logic::event::Event>() -> Vec<frogmyr::Rule> {}
    pub(crate) fn restrictions_for<E: vocabulary::logic::event::Event>() -> Vec<rules::Restriction>
    {
    }
    pub(crate) fn hook_restrictions_for<E: vocabulary::logic::hook_event::HookEvent>()
    -> Vec<rules::Restriction> {
    }
    pub(crate) fn registry_rules<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
        candidate: &frogmyr::Atom,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        program_rules: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<bool, legality::TranslationError> {
    }
    #[must_use]
    pub(crate) fn holder_changes<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
        target: rules::Target,
    ) -> Vec<rules::Change> {
    }
    pub(crate) fn pair_facts_for<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        facts: &mut Facts,
        event: &E,
        card: bevy::prelude::Entity,
        holder: bevy::prelude::Entity,
        event_name: &'static str,
        card_ref: &rules::ArgRef,
        holder_ref: &rules::ArgRef,
    ) {
    }
    pub(crate) fn card_restriction_rules<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
        candidate: &frogmyr::Atom,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        event_name: &'static str,
        rules: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<(), legality::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translatable_restriction<E: vocabulary::logic::event::Event>(
        event: &E,
        restriction: &rules::Restriction,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        candidate: &frogmyr::Atom,
    ) -> bool {
    }
    pub(crate) fn translate_arg_amount(
        condition: &rules::Condition,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    pub(crate) fn translate_activation_condition(
        condition: &rules::Condition,
        holder: &rules::ArgRef,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    pub(crate) fn translate_condition(
        condition: &rules::Condition,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        subject: &'static str,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    pub(crate) fn translate_active_player_of_controller(
        condition: &rules::Condition,
        subject: &'static str,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    pub(crate) fn translate_active_player_of_owner(
        condition: &rules::Condition,
        subject: &'static str,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translate_controller_of_holder(subject: &'static str) -> Vec<frogmyr::Literal> {}
    #[must_use]
    pub(crate) fn step_literal(step: turns::Step) -> Vec<frogmyr::Literal> {}
    #[must_use]
    pub(crate) fn translate_zone_is(zone: vocabulary::terms::ZoneName) -> Vec<frogmyr::Literal> {}
    pub(crate) fn translate_subject_condition(
        condition: &rules::Condition,
        holder: Option<rules::ArgRef>,
        subject: &'static str,
    ) -> Result<Option<Vec<frogmyr::Literal>>, legality::TranslationError> {
    }
    pub(crate) fn translate_characteristic_condition(
        condition: &rules::Condition,
        characteristic: rules::Characteristic,
        comparison: &rules::Comparison,
        holder: Option<rules::ArgRef>,
        subject: &'static str,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    pub(crate) fn translate_points_to_subject(
        condition: &rules::Condition,
        holder: Option<rules::ArgRef>,
        subject: &'static str,
    ) -> Option<Vec<frogmyr::Literal>> {
    }
    #[must_use]
    pub(crate) fn translate_owner_points_to(subject: &'static str) -> Vec<frogmyr::Literal> {}
    pub(crate) fn translate_controller_subject(
        condition: &rules::Condition,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        id: &rules::ArgId,
        inner: &rules::Condition,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    #[must_use]
    pub(crate) fn untranslated_waiver<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
        id: rules::RestrictionId,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        candidate: &frogmyr::Atom,
        proposal: Option<&HashMap<Entity, u32>>,
    ) -> bool {
    }
    pub(crate) fn waiver_rules<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
        id: rules::RestrictionId,
        candidate: &frogmyr::Atom,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        event_name: &'static str,
        rules: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<(), legality::TranslationError> {
    }
    pub(crate) fn translate_holds(
        condition: &rules::Condition,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        subject: &'static str,
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<frogmyr::Atom, legality::TranslationError> {
    }
    pub(crate) fn translate_trigger_condition(
        condition: &rules::Condition,
        subject: &'static str,
        source: &frogmyr::Term,
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
        viewpoint_is_none: bool,
    ) -> Result<frogmyr::Atom, legality::TranslationError> {
    }
    pub(crate) fn trigger_controlled_by_literals(
        condition: &rules::Condition,
        set: rules::Players,
        subject: &'static str,
        source: &frogmyr::Term,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    pub(crate) fn trigger_leaf(
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
        literals: Vec<frogmyr::Literal>,
    ) -> frogmyr::Atom {
    }
    #[must_use]
    pub(crate) fn trigger_of_subject(reference: &rules::ArgRef) -> Option<&'static str> {}
    #[must_use]
    pub(crate) fn trigger_event_is_matches(
        id: &rules::EventId,
        holder: &rules::ArgRef,
        subject: &'static str,
    ) -> bool {
    }
    pub(crate) fn translate_trigger_atom(
        condition: &rules::Condition,
        subject: &'static str,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    pub(crate) fn translate_trigger_compound(
        condition: &rules::Condition,
        subject: &'static str,
        source: &frogmyr::Term,
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
        viewpoint_is_none: bool,
    ) -> Result<frogmyr::Atom, legality::TranslationError> {
    }
    pub(crate) fn translate_trigger_count(
        filter: &rules::Condition,
        comparison: &rules::Comparison,
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<frogmyr::Atom, legality::TranslationError> {
    }
    pub(crate) fn compile_attack_trigger(
        answers: &rules::Rules,
        event: &events::Attack,
        source: Entity,
        ability: &abilities::TriggeredAbility,
        ability_ordinal: usize,
    ) -> Result<Option<Vec<frogmyr::Rule>>, legality::TranslationError> {
    }
    pub(crate) fn compile_cast_trigger(
        answers: &rules::Rules,
        event: &events::Cast,
        source: Entity,
        ability: &abilities::TriggeredAbility,
        ability_ordinal: usize,
    ) -> Result<Option<Vec<frogmyr::Rule>>, legality::TranslationError> {
    }
    pub(crate) fn source_of_holds(
        child: frogmyr::Atom,
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> frogmyr::Atom {
    }
    pub(crate) fn translate_source_holds(
        condition: &rules::Condition,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<frogmyr::Atom, legality::TranslationError> {
    }
    pub(crate) fn legality_with_facts<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        event: &E,
        viewer: players::PlayerId,
        facts: &frogmyr::Facts,
    ) -> Result<Option<rules::Legality>, legality::TranslationError> {
    }
    pub(crate) fn count_holds(
        filter: &rules::Condition,
        comparison: &rules::Comparison,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<frogmyr::Atom, legality::TranslationError> {
    }
    pub(crate) fn count_part_literals(
        part: &rules::Condition,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        counted_object: &'static str,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    pub(crate) fn happened_cast_count(
        condition: &rules::Condition,
        comparison: &rules::Comparison,
        candidate_is_cast: bool,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    pub(crate) fn happened_holds(
        condition: &rules::Condition,
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<frogmyr::Atom, legality::TranslationError> {
    }
    pub(crate) fn happened_provided_holds(
        condition: &rules::Condition,
        provided: &vocabulary::terms::ProvidedEvent,
        comparison: &rules::Comparison,
        candidate: &frogmyr::Atom,
        body: &[frogmyr::Literal],
        head: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
    ) -> Result<frogmyr::Atom, legality::TranslationError> {
    }
    pub(crate) fn holds_head(index: usize) -> frogmyr::Atom {}
    pub(crate) fn holds_name(index: usize) -> frogmyr::Rel {}
    #[must_use]
    pub(crate) fn build_pick_program(
        answers: &rules::Rules,
        pick: &actions::PickChoice,
    ) -> Result<frogmyr::Program, legality::TranslationError> {
    }
    pub(crate) fn pick_candidate_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        pick: &actions::PickChoice,
    ) {
    }
    #[must_use]
    pub(crate) fn translate_pick_controlled_by(
        answers: &rules::Rules,
        set: rules::Players,
        context: events::AbilityContext,
    ) -> Result<Vec<Vec<frogmyr::Literal>>, legality::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translate_pick_characteristic(
        answers: &rules::Rules,
        condition: &rules::Condition,
        context: events::AbilityContext,
    ) -> Result<Vec<frogmyr::Literal>, legality::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translate_pick_filter(
        answers: &rules::Rules,
        filter: &effects::Filter,
        context: events::AbilityContext,
    ) -> Result<Vec<Vec<frogmyr::Literal>>, legality::TranslationError> {
    }
    pub(crate) fn pick_check_rules<E: vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        pick: &actions::PickChoice,
        build: impl Fn(bevy::prelude::Entity) -> E,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        program_rules: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<(), legality::TranslationError> {
    }
    #[must_use]
    pub(crate) fn event_refs<E: vocabulary::logic::event::Event>()
    -> Option<(rules::ArgRef, rules::ArgRef)> {
    }
}

impl DatalogLegality {
    pub(crate) const fn step_symbol(step: turns::Step) -> &'static str {
        match step {
            turns::Step::Untap => "Untap",
            turns::Step::Upkeep => "Upkeep",
            turns::Step::Draw => "Draw",
            turns::Step::PrecombatMain => "PrecombatMain",
            turns::Step::BeginningOfCombat => "BeginningOfCombat",
            turns::Step::DeclareAttackers => "DeclareAttackers",
            turns::Step::DeclareBlockers => "DeclareBlockers",
            turns::Step::CombatDamage => "CombatDamage",
            turns::Step::SecondCombatDamage => "SecondCombatDamage",
            turns::Step::EndOfCombat => "EndOfCombat",
            turns::Step::PostcombatMain => "PostcombatMain",
            turns::Step::End => "End",
            turns::Step::Cleanup => "Cleanup",
        }
    }

    pub(crate) const CARD_VAR: &'static str = vocabulary::datalog::constants::CARD_VAR;
    pub(crate) const PLAYER_VAR: &'static str = vocabulary::datalog::constants::PLAYER_VAR;
    pub(crate) const ABILITY_VAR: &'static str = "Ab";
    pub(crate) const CONTROLLER_VAR: &'static str = "H";
    pub(crate) const SOURCE_VAR: &'static str = "SOURCE";
    pub(crate) const SPELL_VAR: &'static str = "Spell";
    pub(crate) const CASTER_VAR: &'static str = "Caster";
    pub(crate) const ATTACKER_VAR: &'static str = "Attacker";
    pub(crate) const ATTACKED_PLAYER_VAR: &'static str = "AttackedPlayer";
    pub(crate) const SOURCE_CONTROLLER_VAR: &'static str = "SourceController";
    pub(crate) const OBJECT: Rel = Rel("object");
    pub(crate) const ZONE_NAME: Rel = Rel("zone_name");
    pub(crate) const PLAYER_FACT: Rel = Rel("player");
    pub(crate) const PLAY_CANDIDATE: Rel = Rel("play_candidate");
    pub(crate) const CAST_TRIGGER_CANDIDATE: Rel = Rel("cast_trigger_candidate");
    pub(crate) const CAST_TRIGGER_MATCH: Rel = Rel("cast_trigger_match");
    pub(crate) const ATTACK_TRIGGER_CANDIDATE: Rel = Rel("attack_trigger_candidate");
    pub(crate) const ATTACK_TRIGGER_MATCH: Rel = Rel("attack_trigger_match");
    pub(crate) const ATTACK_CANDIDATE: Rel = Rel("attack_candidate");
    pub(crate) const BLOCK_CANDIDATE: Rel = Rel("block_candidate");
    pub(crate) const CARD_TYPE: Rel = vocabulary::datalog::constants::CARD_TYPE;
    pub(crate) const IN_ZONE: Rel = vocabulary::datalog::constants::IN_ZONE;
    pub(crate) const OWNER: Rel = vocabulary::datalog::constants::OWNER;
    pub(crate) const BLOCKING: Rel = vocabulary::datalog::constants::BLOCKING;
    pub(crate) const COST_CHANGE: Rel = Rel("cost_change");
    pub(crate) const PRIORITY: Rel = vocabulary::datalog::constants::PRIORITY;
    pub(crate) const ACTIVE: Rel = vocabulary::datalog::constants::ACTIVE;
    pub(crate) const STEP: Rel = vocabulary::datalog::constants::STEP;
    pub(crate) const MAIN_STEP: Rel = vocabulary::datalog::constants::MAIN_STEP;
    pub(crate) const ON_STACK: Rel = Rel("on_stack");
    pub(crate) const STACK_EMPTY: Rel = vocabulary::datalog::constants::STACK_EMPTY;
    pub(crate) const LAND_PLAY_AVAILABLE: Rel = vocabulary::datalog::constants::LAND_PLAY_AVAILABLE;
    pub(crate) const WAIVED: Rel = vocabulary::datalog::constants::WAIVED;
    pub(crate) const VIOLATES: Rel = Rel("violates");
    pub(crate) const ADDED: Rel = Rel("added");
    pub(crate) const SOURCE: Rel = Rel("source");
    pub(crate) const SOURCE_OF: Rel = Rel("source_of");
    pub(crate) const CONTROLLER: Rel = vocabulary::datalog::constants::CONTROLLER;
    pub(crate) const YOU_CONTROL: Rel = vocabulary::datalog::constants::YOU_CONTROL;
    pub(crate) const OPPONENT: Rel = Rel("opponent");
    pub(crate) const HAPPENED: Rel = Rel("happened");
    pub(crate) const WAS: Rel = Rel("was");
    pub(crate) const TURN_NUMBER: Rel = Rel("turn_number");
    pub(crate) const DID_CAST: Rel = Rel("did_cast");
    pub(crate) const DID_PLAY: Rel = Rel("did_play");
    pub(crate) const DID_ATTACK: Rel = Rel("did_attack");
    pub(crate) const DID_DECLARE_BLOCKER: Rel = Rel("did_declare_blocker");
    pub(crate) const DID_PUT_INTO_GRAVEYARD: Rel = Rel("did_put_into_graveyard");
    pub(crate) const DID_ACTIVATE: Rel = Rel("did_activate");
    pub(crate) const ACTIVATED_ABILITY: Rel = Rel("activated_ability");
    pub(crate) const ACTIVATION_LIMIT: Rel = Rel("activation_limit");
    pub(crate) const ACTIVATION_IS_MANA_ABILITY: Rel = Rel("activation_is_mana_ability");
    pub(crate) const ACTIVATION_PERMANENT_SYMBOLS: Rel = Rel("activation_permanent_symbols");
    pub(crate) const ACTIVATION_PERMANENT_KIND: Rel = Rel("activation_permanent_kind");
    pub(crate) const ACTIVATION_TIMING: Rel = Rel("activation_timing");
    pub(crate) const ACTIVATION_ZONE: Rel = Rel("activation_zone");
    pub(crate) const WAIVED_ACTIVATE: Rel = Rel("waived_activate");
    pub(crate) const ADDED_ACTIVATE: Rel = Rel("added_activate");
    pub(crate) const HAS_KEYWORD: Rel = vocabulary::datalog::constants::HAS_KEYWORD;
    pub(crate) const CHARACTERISTIC: Rel = Rel("characteristic");
    pub(crate) const COUNTERS: Rel = Rel("counters");
    pub(crate) const POINTS_TO: Rel = Rel("points_to");
    pub(crate) const HAS: Rel = vocabulary::datalog::constants::HAS;
    pub(crate) const CREATURE: &'static str = vocabulary::datalog::constants::CREATURE;
    pub(crate) const ON_BATTLEFIELD: &'static str = vocabulary::datalog::constants::ON_BATTLEFIELD;
    pub(crate) const TAPPED: &'static str = vocabulary::datalog::constants::TAPPED;
    pub(crate) const SUMMONING_SICK: &'static str = vocabulary::datalog::constants::SUMMONING_SICK;
    pub(crate) const LAND: &'static str = vocabulary::datalog::constants::LAND;
}

impl DatalogLegality {
    #[must_use]
    pub(crate) const fn card_type_name(card_type: cards::CardType) -> &'static str {
        match card_type {
            cards::CardType::Creature => "Creature",
            cards::CardType::Instant => "Instant",
            cards::CardType::Sorcery => "Sorcery",
            cards::CardType::Land => Self::LAND,
            cards::CardType::Artifact => "Artifact",
            cards::CardType::Enchantment => "Enchantment",
            cards::CardType::Planeswalker => "Planeswalker",
        }
    }
    #[must_use]
    pub(crate) const fn supertype_name(supertype: cards::Supertype) -> &'static str {
        match supertype {
            cards::Supertype::Basic => "Basic",
            cards::Supertype::Legendary => "Legendary",
            cards::Supertype::Ongoing => "Ongoing",
            cards::Supertype::Snow => "Snow",
            cards::Supertype::World => "World",
        }
    }
    #[must_use]
    pub(crate) const fn comparison_operator(
        comparison: &rules::Comparison,
    ) -> Option<(CmpOp, i32)> {
        match comparison {
            rules::Comparison::OrMore(threshold) => Some((CmpOp::Ge, *threshold)),
            rules::Comparison::OrLess(threshold) => Some((CmpOp::Le, *threshold)),
            rules::Comparison::Exactly(threshold) => Some((CmpOp::Eq, *threshold)),
            rules::Comparison::GreaterThan(threshold) => Some((CmpOp::Gt, *threshold)),
            rules::Comparison::LessThan(threshold) => Some((CmpOp::Lt, *threshold)),
            rules::Comparison::Characteristic(..) | rules::Comparison::PlayerQuantity(..) => None,
        }
    }
    #[must_use]
    pub(crate) const fn color_name(color: cards::Color) -> &'static str {
        match color {
            cards::Color::White => "White",
            cards::Color::Blue => "Blue",
            cards::Color::Black => "Black",
            cards::Color::Red => "Red",
            cards::Color::Green => "Green",
        }
    }
    #[must_use]
    pub(crate) fn cost_change_zone_error(
        pattern: vocabulary::terms::CostPattern,
    ) -> Option<rules::Condition> {
        match &pattern.from {
            Some(vocabulary::terms::OriginZone::In(name)) => Some(rules::Condition::ZoneIs(*name)),
            Some(vocabulary::terms::OriginZone::NotIn(name)) => {
                Some(!rules::Condition::ZoneIs(*name))
            }
            None => None,
        }
    }
}

#[rustfmt::skip]
impl DatalogLegality {
    #[must_use]
    pub(crate) const fn zone_name(zone: zones::ZoneName) -> &'static str { vocabulary::datalog::Symbols::zone(zone) }
}

impl DatalogLegality {
    #[must_use]
    pub(crate) fn ordered_activated_abilities(
        definition: &cards::CardDefinition,
    ) -> Vec<abilities::ActivatedAbility> {
        let mut abilities: Vec<abilities::ActivatedAbility> =
            definition.activated_abilities().cloned().collect();
        abilities.extend(
            definition.keywords().flat_map(|keyword| keyword.abilities()).filter_map(
                |modification| match modification {
                    abilities::Modification::Activated(ability) => Some(*ability),
                    _ => None,
                },
            ),
        );
        abilities
    }
}

impl DatalogLegality {
    pub(crate) fn controller_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        entity: bevy::prelude::Entity,
    ) {
        if let Some(controller) =
            answers.entities.get(entity).ok().and_then(|found| found.get::<cards::Controller>())
        {
            let _ = facts.add(
                Self::CONTROLLER,
                vec![
                    Value::Entity(entity.to_bits()),
                    Value::Entity((***controller).to_bits()),
                ],
            );
        }
    }
}

impl DatalogLegality {
    pub(crate) fn holds_index(name: frogmyr::Rel) -> Option<usize> {
        let parsed: usize = name.strip_prefix("holds_")?.parse().ok()?;
        (Self::holds_name(parsed) == name).then_some(parsed)
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::legality::DatalogLegality;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use frogmyr::Value;

    #[test]
    fn test_usage() -> TestResult {
        assert_eq!(*legality::DatalogLegality::VIOLATES, "violates");
        assert_eq!(*legality::DatalogLegality::ZONE_NAME, "zone_name");
        assert_eq!(*legality::DatalogLegality::SOURCE, "source");
        assert_eq!(*legality::DatalogLegality::SOURCE_OF, "source_of");
        assert_eq!(*legality::DatalogLegality::CONTROLLER, "controller");
        assert_eq!(*legality::DatalogLegality::YOU_CONTROL, "you_control");
        assert_eq!(*legality::DatalogLegality::OPPONENT, "opponent");
        assert_eq!(*legality::DatalogLegality::PLAY_CANDIDATE, "play_candidate");
        assert_eq!(
            DatalogLegality::event_refs::<events::Play>(),
            Some((
                rules::ArgRef::Arg(events::Play::CARD),
                rules::ArgRef::Arg(events::Play::PLAYER),
            ))
        );
        assert_eq!(
            DatalogLegality::event_refs::<events::DeclareBlocker>(),
            Some((
                rules::ArgRef::Arg(events::DeclareBlocker::BLOCKER),
                rules::ArgRef::Arg(events::DeclareBlocker::ATTACKER),
            ))
        );
        assert_eq!(*legality::DatalogLegality::HAS, "has");
        assert_eq!(legality::DatalogLegality::CREATURE, "creature");
        assert_eq!(legality::DatalogLegality::ON_BATTLEFIELD, "on_battlefield");
        assert_eq!(legality::DatalogLegality::TAPPED, "tapped");
        assert_eq!(legality::DatalogLegality::SUMMONING_SICK, "summoning_sick");
        assert_eq!(
            legality::DatalogLegality::card_type_name(cards::CardType::Land),
            "Land"
        );
        assert_eq!(
            DatalogLegality::supertype_name(cards::Supertype::Legendary),
            "Legendary"
        );
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let facts = DatalogLegality::project_facts(answers, players::PlayerId(*p1));
            assert!(facts.contains(
                &legality::DatalogLegality::OBJECT,
                &[Value::Entity(forest.to_bits())]
            ));
        })
        .unwrap();
        Ok(())
    }
}
