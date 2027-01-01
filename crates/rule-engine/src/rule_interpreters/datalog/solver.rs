use std::collections::BTreeSet;
use std::collections::HashMap;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Facts;
use frogmyr::Literal;
use frogmyr::Program;
use frogmyr::Rel;
use frogmyr::Term;
use frogmyr::Value;

use crate::actions;
use crate::cards;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use crate::turns;
use crate::zones;
use magic_vocabulary::terms;

#[derive(Debug, Clone, Copy)]
pub struct Solver;

pub type PaidSet = Vec<(terms::KeywordId, u32)>;
pub type PaidAssignments = Vec<(Option<(terms::KeywordId, u32)>, PaidSet)>;

#[atomic_delegates]
impl Solver {
    #[must_use]
    pub fn project_facts(answers: &datalog::Answers, viewer: players::PlayerId) -> Facts {}
    #[must_use]
    pub fn project_facts_with(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) -> Facts {
    }
    pub fn project_facts_for(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        needed: &BTreeSet<Rel>,
    ) -> Result<Facts, datalog::TranslationError> {
    }
    pub fn project_facts_for_program(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        program: &Program,
    ) -> Result<Facts, datalog::TranslationError> {
    }
    #[must_use]
    pub fn project_facts_with_blocking(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        assignments: &[actions::BlockAssignment],
    ) -> Facts {
    }
    #[must_use]
    pub fn build_program<E: datalog::traits::datalog_event::DatalogEvent>(
        answers: &datalog::Answers,
        event: &E,
    ) -> Result<Program, datalog::TranslationError> {
    }
    pub fn legality<E: datalog::traits::datalog_event::DatalogEvent>(
        answers: &datalog::Answers,
        event: &E,
        viewer: players::PlayerId,
    ) -> Result<Option<rules::Legality>, datalog::TranslationError> {
    }
    pub fn legality_with_proposal<E: datalog::traits::datalog_event::DatalogEvent>(
        answers: &datalog::Answers,
        event: &E,
        viewer: players::PlayerId,
        assignments: &[actions::BlockAssignment],
    ) -> Result<Option<rules::Legality>, datalog::TranslationError> {
    }
    #[must_use]
    pub fn legal_actions(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
    ) -> Result<actions::LegalActions, datalog::TranslationError> {
    }
    pub fn pick_candidates(
        answers: &datalog::Answers,
        pick: &actions::PickChoice,
        viewer: players::PlayerId,
    ) -> Result<Vec<(Entity, rules::Legality)>, datalog::TranslationError> {
    }
    #[must_use]
    pub fn legal_modes(
        answers: &datalog::Answers,
        spell: Entity,
        controller: players::PlayerId,
        form: magic_vocabulary::terms::CastForm,
        modes: &magic_vocabulary::terms::Modes,
        failures: &mut datalog::TranslationFailures,
    ) -> std::collections::BTreeSet<usize> {
    }
    #[must_use]
    pub fn fused_targets_legal(
        answers: &datalog::Answers,
        spell: Entity,
        controller: players::PlayerId,
        considered: &cards::CardDefinition,
        paid_alternative: stack::PaidAlternative,
        paid_additional: stack::PaidAdditional<'_>,
        failures: &mut datalog::TranslationFailures,
    ) -> bool {
    }
    pub fn recheck_cast_verdict(
        answers: &datalog::Answers,
        card: Entity,
        viewer: players::PlayerId,
        form: magic_vocabulary::terms::CastForm,
        verdict: rules::Legality,
        failures: &mut datalog::TranslationFailures,
    ) -> rules::Legality {
    }
    pub fn payment_choice(
        answers: &datalog::Answers,
        failures: &mut datalog::TranslationFailures,
        spell: Entity,
        controller: players::PlayerId,
        kind: &stack::PaymentChoice,
        unpaid: &cards::Mana,
    ) -> Option<actions::PickChoice> {
    }
    #[must_use]
    pub fn tap_others_choice(
        player: players::PlayerId,
        pick_source: Option<Entity>,
        source: Entity,
        spec: magic_vocabulary::terms::TapOthers,
        candidates: u32,
    ) -> actions::PickChoice {
    }
    #[must_use]
    pub fn enough_tap_others_candidates(
        answers: &datalog::Answers,
        source: Entity,
        player: players::PlayerId,
        spec: magic_vocabulary::terms::TapOthers,
    ) -> Option<u32> {
    }
    #[must_use]
    pub const fn return_to_hand_choice(
        player: players::PlayerId,
        pick_source: Option<Entity>,
        source: Entity,
        filter: magic_vocabulary::logic::Filter,
    ) -> actions::PickChoice {
    }
    #[must_use]
    pub fn return_candidates(
        answers: &datalog::Answers,
        source: Entity,
        player: players::PlayerId,
        filter: &magic_vocabulary::logic::Filter,
    ) -> Option<u32> {
    }
    #[must_use]
    pub fn exile_materials_choice(
        player: players::PlayerId,
        pick_source: Option<Entity>,
        source: Entity,
        spec: &magic_vocabulary::terms::ExileMaterials,
    ) -> actions::PickChoice {
    }
    #[must_use]
    pub fn enough_exile_materials_candidates(
        answers: &datalog::Answers,
        source: Entity,
        player: players::PlayerId,
        spec: &magic_vocabulary::terms::ExileMaterials,
    ) -> Option<u32> {
    }
    pub fn cost_changes(
        answers: &datalog::Answers,
        spell: Entity,
    ) -> Result<Vec<(Entity, usize, u32)>, datalog::TranslationError> {
    }
    #[must_use]
    pub fn total_mana_cost(
        base: cards::Mana,
        increases: &[cards::Mana],
        reductions: &[cards::Mana],
    ) -> cards::Mana {
    }
    pub fn compare_rule_sets<E: datalog::traits::datalog_event::DatalogEvent>(
        answers: &datalog::Answers,
        event: &E,
        viewer: players::PlayerId,
        expected: Vec<frogmyr::Rule>,
        actual: Vec<frogmyr::Rule>,
    ) -> Result<(), datalog::VerdictDifference> {
    }
}

#[atomic_delegates]
impl Solver {
    #[must_use]
    pub(crate) fn restrictions_apply(
        answers: &datalog::Answers,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
        spell: Entity,
        target: Entity,
    ) -> bool {
    }
    pub(crate) fn collect_paid(
        condition: &rules::Condition,
        alternatives: &mut PaidSet,
        additionals: &mut PaidSet,
    ) {
    }
    #[must_use]
    pub(crate) fn paid_assignments(
        requirements: &[effects::Target],
        base_alternative: Option<(terms::KeywordId, u32)>,
    ) -> PaidAssignments {
    }
    pub(crate) fn push_cast_actions(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        facts: &frogmyr::Facts,
        candidates: &[bevy::prelude::Entity],
        legal: &mut actions::LegalActions,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
    }
    #[must_use]
    pub(crate) fn forms_for(
        answers: &rules::Rules,
        card: bevy::prelude::Entity,
    ) -> Vec<magic_vocabulary::terms::CastForm> {
    }
    pub(crate) fn push_three_term_actions(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        derived: &frogmyr::Facts,
        facts: &frogmyr::Facts,
        active: bool,
        step: turns::Step,
        legal: &mut actions::LegalActions,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
    }
    pub(crate) fn push_activate_actions(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        legal: &mut actions::LegalActions,
        facts: &frogmyr::Facts,
    ) -> Result<(), datalog::TranslationError> {
    }
    pub(crate) fn special_actions(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
    ) -> Vec<(actions::Action, rules::Legality)> {
    }
    #[must_use]
    pub(crate) fn foretell_legality(
        answers: &rules::Rules,
        card: bevy::prelude::Entity,
        player: players::PlayerId,
    ) -> rules::Legality {
    }
    pub(crate) fn push_companion_actions(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        legal: &mut actions::LegalActions,
    ) {
    }
    pub(crate) fn push_turn_conspiracy_face_up_actions(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        legal: &mut actions::LegalActions,
    ) {
    }
    #[must_use]
    pub(crate) fn turn_conspiracy_face_up_legality(
        answers: &rules::Rules,
        card: bevy::prelude::Entity,
        player: players::PlayerId,
    ) -> rules::Legality {
    }
    #[must_use]
    pub(crate) fn companion_legality(
        answers: &rules::Rules,
        card: bevy::prelude::Entity,
        player: players::PlayerId,
    ) -> rules::Legality {
    }
    #[must_use]
    pub(crate) fn special_action_condition_whys<E: magic_vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        card: bevy::prelude::Entity,
        event: &E,
        condition: &rules::Condition,
        restrictions: &rules::SpecialActionRestrictions,
    ) -> Vec<rules::Why> {
    }
    #[must_use]
    pub(crate) fn special_action_whys<E: magic_vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        card: bevy::prelude::Entity,
        player: players::PlayerId,
        event: &E,
        subject: terms::ArgId,
        restrictions: &rules::SpecialActionRestrictions,
        keyword: magic_vocabulary::terms::KeywordId,
    ) -> Vec<rules::Why> {
    }
    #[must_use]
    pub(crate) fn suspend_legality(
        answers: &rules::Rules,
        card: bevy::prelude::Entity,
        player: players::PlayerId,
    ) -> rules::Legality {
    }
    #[must_use]
    pub(crate) fn plot_legality(
        answers: &rules::Rules,
        card: bevy::prelude::Entity,
        player: players::PlayerId,
    ) -> rules::Legality {
    }
    pub(crate) fn push_turn_face_up_actions(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        legal: &mut actions::LegalActions,
    ) {
    }
    #[must_use]
    pub(crate) fn turn_face_up_legality(
        answers: &rules::Rules,
        permanent: bevy::prelude::Entity,
        player: players::PlayerId,
    ) -> rules::Legality {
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
    ) -> Result<Vec<Literal>, datalog::TranslationError> {
    }
    pub(crate) fn legality_or_illegal<E: datalog::traits::datalog_event::DatalogEvent>(
        answers: &datalog::Answers,
        event: &E,
        viewer: players::PlayerId,
        failures: &mut datalog::TranslationFailures,
    ) -> Option<rules::Legality> {
    }
    pub(crate) fn legality_or_illegal_with_proposal<
        E: datalog::traits::datalog_event::DatalogEvent,
    >(
        answers: &datalog::Answers,
        event: &E,
        viewer: players::PlayerId,
        failures: &mut datalog::TranslationFailures,
        assignments: &[actions::BlockAssignment],
    ) -> Option<rules::Legality> {
    }
    #[must_use]
    pub(crate) fn build_all_program(
        answers: &datalog::Answers,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) -> Result<frogmyr::Program, datalog::TranslationError> {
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
    pub(crate) fn candidate_restriction_ids<E: magic_vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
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
    pub(crate) fn project_source(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        facts: &mut Facts,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
    }
    pub(crate) fn project_you_control(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        facts: &mut Facts,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
    }
    pub(crate) fn entity_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        entity: bevy::prelude::Entity,
    ) {
    }
    pub(crate) fn entity_definition_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        entity: bevy::prelude::Entity,
    ) {
    }
    #[must_use]
    pub(crate) fn in_zone_literals(
        zone: magic_vocabulary::terms::ZoneName,
        subject: &'static str,
    ) -> Vec<frogmyr::Literal> {
    }
    #[must_use]
    pub(crate) fn shared_zone_literals(
        zone: magic_vocabulary::terms::ZoneName,
        subject: &'static str,
    ) -> Vec<frogmyr::Literal> {
    }
    #[must_use]
    pub(crate) fn known_subtypes(
        answers: &rules::Rules,
        entity: Entity,
        found: &bevy::ecs::world::EntityRef<'_>,
    ) -> Vec<magic_vocabulary::terms::SubtypeId> {
    }
    pub(crate) fn has_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {}
    pub(crate) fn activation_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {}
    pub(crate) fn counter_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {}
    pub(crate) fn blocking_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {}
    pub(crate) fn designation_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {}
    #[must_use]
    pub(crate) fn event_reasons<E: magic_vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        derived: &frogmyr::Facts,
        candidate: u64,
        source: u64,
        event: &E,
    ) -> Vec<rules::Why> {
    }
    pub(crate) fn extend_activation_program<E: datalog::traits::datalog_event::DatalogEvent>(
        answers: &rules::Rules,
        program: &mut frogmyr::Program,
        event: &E,
    ) -> Option<Value> {
    }
    pub(crate) fn activation_only_if_rules<E: datalog::traits::datalog_event::DatalogEvent>(
        condition: &rules::Condition,
        event: &E,
        next_hold: &mut usize,
    ) -> Result<Vec<frogmyr::Rule>, datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn candidate_for<E: datalog::traits::datalog_event::DatalogEvent>()
    -> Vec<frogmyr::Rule> {
    }
    #[must_use]
    pub(crate) fn bind_legality_shape(condition: &rules::Condition) -> rules::Condition {}
    pub(crate) fn compile_card<E: datalog::traits::datalog_event::DatalogEvent>(
        answers: &rules::Rules,
        source: bevy::prelude::Entity,
        modifications: &[effects::Modification],
    ) -> Result<datalog::CompiledCardRules, datalog::TranslationError> {
    }
    pub(crate) fn compile_card_restrictions<E: magic_vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        source: bevy::prelude::Entity,
        modifications: &[effects::Modification],
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        candidate: &frogmyr::Atom,
        compiled: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
        inputs: &mut Vec<(rules::Target, rules::Change)>,
        restriction_ids: &mut Vec<rules::RestrictionId>,
    ) -> Result<(), datalog::TranslationError> {
    }
    pub(crate) fn compile_card_waivers<E: magic_vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        source: bevy::prelude::Entity,
        modifications: &[effects::Modification],
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        candidate: &frogmyr::Atom,
        restriction_ids: Vec<rules::RestrictionId>,
        compiled: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
        inputs: &mut Vec<(rules::Target, rules::Change)>,
    ) -> Result<(), datalog::TranslationError> {
    }
    pub(crate) fn compile_card_cost_changes(
        answers: &rules::Rules,
        source: bevy::prelude::Entity,
    ) -> Result<Vec<frogmyr::Rule>, datalog::TranslationError> {
    }
    pub(crate) fn compile_cost_change_entry(
        answers: &rules::Rules,
        source: bevy::prelude::Entity,
        ordinal: usize,
        entry: &effects::Modification,
    ) -> Result<Vec<frogmyr::Rule>, datalog::TranslationError> {
    }
    pub(crate) fn cost_change_count_branches(
        answers: &rules::Rules,
        change: &rules::Change,
        source: bevy::prelude::Entity,
    ) -> Result<Option<Vec<Vec<frogmyr::Atom>>>, datalog::TranslationError> {
    }

    #[must_use]
    pub(crate) fn ordered_cost_changes(
        characteristics: &cards::Characteristics,
    ) -> Vec<effects::Modification> {
    }
    #[must_use]
    pub(crate) fn source_scope(
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        change_holder: &rules::ArgRef,
    ) -> Option<datalog::SourceScope> {
    }
    pub(crate) fn scope_rule(
        rule: &mut frogmyr::Rule,
        scope: datalog::SourceScope,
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
    pub(crate) fn project_pair_facts(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        facts: &mut Facts,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
    }
    pub(crate) fn project_declare_blocker_pair_facts(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        facts: &mut Facts,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
    }
    pub(crate) fn pair_facts(
        answers: &rules::Rules,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
        facts: &mut Facts,
        card: bevy::prelude::Entity,
        player: players::PlayerId,
        play_holders: &std::collections::HashSet<bevy::prelude::Entity>,
        cast_holders: &std::collections::HashSet<bevy::prelude::Entity>,
        attack_holders: &std::collections::HashSet<bevy::prelude::Entity>,
        activate_holders: &std::collections::HashSet<bevy::prelude::Entity>,
    ) -> (u64, u64) {
    }
    pub(crate) fn registry_base<E: datalog::traits::datalog_event::DatalogEvent>()
    -> Vec<frogmyr::Rule> {
    }
    pub(crate) fn compile_base_restrictions<E: datalog::traits::datalog_event::DatalogEvent>(
        event: &E,
        candidate: &Atom,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        is_activation: bool,
    ) -> Result<(datalog::CompiledRestrictions, usize), datalog::TranslationError> {
    }
    pub(crate) fn holds_ceiling(rules: &[frogmyr::Rule]) -> usize {}
    pub(crate) fn registry_rules<E: datalog::traits::datalog_event::DatalogEvent>(
        modifications: &rules::ModificationsCache<'_, '_, '_>,
        event: &E,
        candidate: &frogmyr::Atom,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        program_rules: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<bool, datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn holder_changes<E: magic_vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
        event: &E,
        target: rules::Target,
    ) -> Vec<rules::Change> {
    }
    #[must_use]
    pub(crate) fn rule_change_holders(
        answers: &rules::Rules,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) -> datalog::Holders {
    }
    pub(crate) fn pair_facts_for<E: datalog::traits::datalog_event::DatalogEvent>(
        answers: &rules::Rules,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
        facts: &mut Facts,
        event: &E,
        card: bevy::prelude::Entity,
        holder: bevy::prelude::Entity,
        event_name: &'static str,
        card_ref: &rules::ArgRef,
        holder_ref: &rules::ArgRef,
    ) {
    }
    pub(crate) fn card_restriction_rules<E: magic_vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
        event: &E,
        candidate: &frogmyr::Atom,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        event_name: &'static str,
        rules: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<(), datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translatable_restriction<E: magic_vocabulary::logic::event::Event>(
        event: &E,
        restriction: &rules::Restriction,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        candidate: &frogmyr::Atom,
    ) -> bool {
    }
    pub(crate) fn translate_arg_amount(
        condition: &rules::Condition,
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    pub(crate) fn translate_activation_condition(
        condition: &rules::Condition,
        holder: &rules::ArgRef,
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    pub(crate) fn translate_condition(
        condition: &rules::Condition,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        subject: &'static str,
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    pub(crate) fn translate_active_player_of_controller(
        condition: &rules::Condition,
        subject: &'static str,
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    pub(crate) fn translate_active_player_of_owner(
        condition: &rules::Condition,
        subject: &'static str,
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translate_controller_of_holder(subject: &'static str) -> Vec<frogmyr::Literal> {}
    #[must_use]
    pub(crate) fn step_literal(step: turns::Step) -> Vec<frogmyr::Literal> {}
    #[must_use]
    pub(crate) fn translate_zone_is(
        zone: magic_vocabulary::terms::ZoneName,
    ) -> Vec<frogmyr::Literal> {
    }
    pub(crate) fn translate_subject_condition(
        condition: &rules::Condition,
        holder: Option<rules::ArgRef>,
        subject: &'static str,
    ) -> Result<Option<Vec<frogmyr::Literal>>, datalog::TranslationError> {
    }
    pub(crate) fn translate_pick_condition(
        answers: &rules::Rules,
        condition: &rules::Condition,
        context: events::AbilityContext,
    ) -> Result<Vec<Vec<frogmyr::Literal>>, datalog::TranslationError> {
    }
    pub(crate) fn translate_negated_pick_condition(
        answers: &rules::Rules,
        inner: &rules::Condition,
        context: events::AbilityContext,
    ) -> Result<Vec<Vec<frogmyr::Literal>>, datalog::TranslationError> {
    }
    pub(crate) fn grounded_holder(
        answers: &rules::Rules,
        reference: rules::ArgRef,
        inner: &rules::Condition,
        context: events::AbilityContext,
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    pub(crate) fn translate_characteristic_condition(
        condition: &rules::Condition,
        characteristic: rules::Characteristic,
        comparison: &rules::Comparison,
        holder: Option<rules::ArgRef>,
        subject: &'static str,
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    pub(crate) fn translate_points_to_subject(
        condition: &rules::Condition,
        holder: Option<rules::ArgRef>,
        subject: &'static str,
    ) -> Option<Vec<frogmyr::Literal>> {
    }
    pub(crate) fn translate_subject_is_one_of_these_players(
        set: rules::Players,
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
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn untranslated_waiver<E: magic_vocabulary::logic::event::Event>(
        answers: &rules::Rules,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
        event: &E,
        id: rules::RestrictionId,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        candidate: &frogmyr::Atom,
        proposal: Option<&HashMap<Entity, u32>>,
    ) -> bool {
    }
    pub(crate) fn waiver_rules<E: magic_vocabulary::logic::event::Event>(
        modifications: &rules::ModificationsCache<'_, '_, '_>,
        event: &E,
        id: rules::RestrictionId,
        candidate: &frogmyr::Atom,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        event_name: &'static str,
        rules: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<(), datalog::TranslationError> {
    }
    pub(crate) fn translate_holds(
        condition: &rules::Condition,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        subject: &'static str,
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<frogmyr::Atom, datalog::TranslationError> {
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
    ) -> Result<frogmyr::Atom, datalog::TranslationError> {
    }
    pub(crate) fn legality_with_facts<E: datalog::traits::datalog_event::DatalogEvent>(
        answers: &datalog::Answers,
        event: &E,
        viewer: players::PlayerId,
        facts: &frogmyr::Facts,
    ) -> Result<Option<rules::Legality>, datalog::TranslationError> {
    }
    pub(crate) fn legality_with_facts_in_form(
        answers: &datalog::Answers,
        event: &events::Cast,
        viewer: players::PlayerId,
        facts: &frogmyr::Facts,
        form: magic_vocabulary::terms::CastForm,
    ) -> Result<Option<rules::Legality>, datalog::TranslationError> {
    }
    pub(crate) fn legality_or_illegal_in_form(
        answers: &datalog::Answers,
        event: &events::Cast,
        viewer: players::PlayerId,
        failures: &mut datalog::TranslationFailures,
        form: magic_vocabulary::terms::CastForm,
    ) -> Option<rules::Legality> {
    }
    pub(crate) fn form_facts(
        answers: &rules::Rules,
        facts: &mut frogmyr::Facts,
        card: bevy::prelude::Entity,
        caster: players::PlayerId,
        form: magic_vocabulary::terms::CastForm,
    ) {
    }
    pub(crate) fn announced_form_facts(
        answers: &rules::Rules,
        facts: &mut frogmyr::Facts,
        card: bevy::prelude::Entity,
        caster: players::PlayerId,
        form: magic_vocabulary::terms::CastForm,
    ) {
    }
    pub(crate) fn count_holds(
        filter: &rules::Condition,
        comparison: &rules::Comparison,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<frogmyr::Atom, datalog::TranslationError> {
    }
    pub(crate) fn count_part_literals(
        part: &rules::Condition,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        counted_object: &'static str,
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    pub(crate) fn happened_cast_count(
        condition: &rules::Condition,
        comparison: &rules::Comparison,
        candidate_is_cast: bool,
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    pub(crate) fn happened_holds(
        condition: &rules::Condition,
        subject: &'static str,
        candidate: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<frogmyr::Atom, datalog::TranslationError> {
    }
    pub(crate) fn died_subject_of(inner: &rules::EventPattern) -> Option<rules::Condition> {}
    pub(crate) fn cast_caster_of(inner: &rules::EventPattern) -> Option<rules::Players> {}
    pub(crate) fn happened_provided_holds(
        condition: &rules::Condition,
        provided: &magic_vocabulary::terms::ProvidedEvent,
        comparison: &rules::Comparison,
        subject: &'static str,
        candidate: &frogmyr::Atom,
        body: &[frogmyr::Literal],
        head: &frogmyr::Atom,
        holds: &mut Vec<frogmyr::Rule>,
    ) -> Result<frogmyr::Atom, datalog::TranslationError> {
    }
    pub(crate) fn zone_check_literals(
        definition: &rules::Condition,
        event_id: magic_vocabulary::terms::EventId,
        event_specs: usize,
        root: &rules::Condition,
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    pub(crate) fn holds_head(index: usize) -> frogmyr::Atom {}
    pub(crate) fn holds_name(index: usize) -> frogmyr::Rel {}
    #[must_use]
    pub(crate) fn build_pick_program(
        answers: &rules::Rules,
        pick: &actions::PickChoice,
    ) -> Result<frogmyr::Program, datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn triple(name: &'static str) -> frogmyr::Atom {}
    pub(crate) fn pick_candidate_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        pick: &actions::PickChoice,
    ) {
    }
    #[must_use]
    pub(crate) fn searched_zone_cards(
        answers: &rules::Rules,
        facts: &mut Facts,
        zone: magic_vocabulary::terms::Zone,
        player: players::PlayerId,
    ) -> Vec<Entity> {
    }
    pub(crate) fn waive_untranslated_restrictions(
        answers: &rules::Rules,
        facts: &mut Facts,
        source: Entity,
        listed: &[Entity],
    ) {
    }
    #[must_use]
    pub(crate) fn translate_pick_controlled_by(
        answers: &rules::Rules,
        set: rules::Players,
        context: events::AbilityContext,
    ) -> Result<Vec<Vec<frogmyr::Literal>>, datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translate_pick_is_one_of_these_players(
        answers: &rules::Rules,
        set: rules::Players,
        context: events::AbilityContext,
    ) -> Result<Vec<Vec<frogmyr::Literal>>, datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translate_pick_owned_by(
        answers: &rules::Rules,
        set: rules::Players,
        context: events::AbilityContext,
    ) -> Result<Vec<Vec<frogmyr::Literal>>, datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translate_pick_controller_points_to(
        answers: &rules::Rules,
        reference: rules::ArgRef,
        context: events::AbilityContext,
    ) -> Result<Vec<Vec<frogmyr::Literal>>, datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translate_pick_owner_points_to(
        answers: &rules::Rules,
        reference: rules::ArgRef,
        context: events::AbilityContext,
    ) -> Result<Vec<Vec<frogmyr::Literal>>, datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translate_pick_in_zone_of(
        answers: &rules::Rules,
        zone: magic_vocabulary::terms::ZoneName,
        set: rules::Players,
        context: events::AbilityContext,
    ) -> Result<Vec<Vec<frogmyr::Literal>>, datalog::TranslationError> {
    }
    #[must_use]
    pub(crate) fn translate_pick_characteristic(
        answers: &rules::Rules,
        condition: &rules::Condition,
        context: events::AbilityContext,
    ) -> Result<Vec<frogmyr::Literal>, datalog::TranslationError> {
    }
    pub(crate) fn pick_check_rules<E: datalog::traits::datalog_event::DatalogEvent>(
        answers: &rules::Rules,
        pick: &actions::PickChoice,
        build: impl Fn(bevy::prelude::Entity) -> E,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        program_rules: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<(), datalog::TranslationError> {
    }
}

impl Solver {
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

    pub(crate) const ABILITY_VAR: &'static str = "Ab";
    pub(crate) const CONTROLLER_VAR: &'static str = "H";
    pub(crate) const SOURCE_VAR: &'static str = "SOURCE";
    pub(crate) const OBJECT: Rel = Rel("object");
    pub(crate) const ZONE_NAME: Rel = Rel("zone_name");
    pub(crate) const PLAYER_FACT: Rel = Rel("player");
    pub(crate) const PLAY_CANDIDATE: Rel = Rel("play_candidate");
    pub(crate) const ATTACK_CANDIDATE: Rel = Rel("attack_candidate");
    pub(crate) const BLOCK_CANDIDATE: Rel = Rel("block_candidate");
    pub(crate) const COST_CHANGE: Rel = Rel("cost_change");
    pub(crate) const ON_STACK: Rel = Rel("on_stack");
    pub(crate) const CAST_FORM_CARD: Rel = Rel("cast_form_card");
    pub(crate) const CAST_FORM: Rel = Rel("cast_form");
    pub(crate) const CAST_FORM_ALTERNATIVE: Rel = Rel("cast_form_alternative");
    pub(crate) const NORMAL_ZONE_PERMISSION: Rel = Rel("normal_zone_permission");
    pub(crate) const ANNOUNCED_FORM_USABLE: Rel = Rel("announced_form_usable");
    pub(crate) const CONSIDERED_CARD_TYPE: Rel = Rel("considered_card_type");
    pub(crate) const CONSIDERED_COLOR: Rel = Rel("considered_color");
    pub(crate) const CONSIDERED_SUBTYPE: Rel = Rel("considered_subtype");
    pub(crate) const CONSIDERED_SUPERTYPE: Rel = Rel("considered_supertype");
    pub(crate) const CONSIDERED_HAS_KEYWORD: Rel = Rel("considered_has_keyword");
    pub(crate) const CONSIDERED_CHARACTERISTIC: Rel = Rel("considered_characteristic");
    pub(crate) const ADDED: Rel = Rel("added");
    pub(crate) const SOURCE: Rel = Rel("source");
    pub(crate) const SOURCE_OF: Rel = Rel("source_of");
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
    pub(crate) const CHARACTERISTIC: Rel = Rel("characteristic");
    pub(crate) const COUNTERS: Rel = Rel("counters");
    pub(crate) const POINTS_TO: Rel = Rel("points_to");
    pub(crate) const PROJECTORS: &[datalog::FactProjector] = &[
        datalog::FactProjector {
            name: "players",
            produces: &[Self::PLAYER_FACT, Self::OPPONENT],
            run: Self::project_players,
        },
        datalog::FactProjector {
            name: "source",
            produces: &[Self::SOURCE],
            run: Self::project_source,
        },
        datalog::FactProjector {
            name: "entity_facts",
            produces: &[
                Self::OBJECT,
                datalog::CARD_TYPE,
                datalog::SUPERTYPE,
                Self::CHARACTERISTIC,
                datalog::COLOR,
                datalog::SUBTYPE,
                Self::ON_STACK,
                datalog::CAST_FROM,
                datalog::IN_ZONE,
                datalog::OWNER,
                datalog::HAS_KEYWORD,
                datalog::HAS_DESIGNATION,
                datalog::NAME,
                Self::POINTS_TO,
                datalog::CONTROLLER,
                Self::COUNTERS,
                datalog::BLOCKING,
            ],
            run: Self::project_entity_facts,
        },
        datalog::FactProjector {
            name: "has_facts",
            produces: &[datalog::HAS, datalog::ATTACKING_PLAYER],
            run: Self::project_has_facts,
        },
        datalog::FactProjector {
            name: "activation_facts",
            produces: &[
                Self::ACTIVATED_ABILITY,
                Self::ACTIVATION_IS_MANA_ABILITY,
                Self::ACTIVATION_PERMANENT_SYMBOLS,
                Self::ACTIVATION_PERMANENT_KIND,
                Self::ACTIVATION_TIMING,
                Self::ACTIVATION_LIMIT,
                Self::ACTIVATION_ZONE,
            ],
            run: Self::project_activation_facts,
        },
        datalog::FactProjector {
            name: "you_control",
            produces: &[datalog::YOU_CONTROL],
            run: Self::project_you_control,
        },
        datalog::FactProjector {
            name: "turn_facts",
            produces: &[
                datalog::PRIORITY,
                datalog::ACTIVE,
                Self::TURN_NUMBER,
                datalog::STEP,
                datalog::MAIN_STEP,
            ],
            run: Self::project_turn_facts,
        },
        datalog::FactProjector {
            name: "stack_facts",
            produces: &[datalog::STACK_EMPTY, Self::SOURCE_OF],
            run: Self::project_stack_facts,
        },
        datalog::FactProjector {
            name: "history_facts",
            produces: &[
                Self::HAPPENED,
                Self::WAS,
                Self::DID_ACTIVATE,
                Self::DID_CAST,
                Self::DID_PLAY,
                Self::DID_ATTACK,
                Self::DID_DECLARE_BLOCKER,
                Self::DID_PUT_INTO_GRAVEYARD,
                datalog::CARD_TYPE,
            ],
            run: Self::project_history_facts,
        },
        datalog::FactProjector {
            name: "zone_name",
            produces: &[Self::ZONE_NAME],
            run: Self::project_zone_name,
        },
        datalog::FactProjector {
            name: "pair_facts",
            produces: &[
                datalog::WAIVED,
                Self::WAIVED_ACTIVATE,
                Self::ADDED,
                Self::ADDED_ACTIVATE,
                datalog::LAND_PLAY_AVAILABLE,
            ],
            run: Self::project_pair_facts,
        },
        datalog::FactProjector {
            name: "declare_blocker_pair_facts",
            produces: &[datalog::WAIVED, Self::ADDED],
            run: Self::project_declare_blocker_pair_facts,
        },
    ];
}

impl Solver {
    #[must_use]
    pub(crate) const fn card_type_name(card_type: cards::CardType) -> &'static str {
        match card_type {
            cards::CardType::Creature => "Creature",
            cards::CardType::Instant => "Instant",
            cards::CardType::Sorcery => "Sorcery",
            cards::CardType::Land => datalog::LAND,
            cards::CardType::Artifact => "Artifact",
            cards::CardType::Enchantment => "Enchantment",
            cards::CardType::Planeswalker => "Planeswalker",
            cards::CardType::Conspiracy => "Conspiracy",
            cards::CardType::Kindred => "Kindred",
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
    pub(crate) fn cast_origin_literals(
        spell_term: Term,
        origin: magic_vocabulary::terms::OriginZone,
    ) -> Vec<Literal> {
        let (name, not_in) = match origin {
            magic_vocabulary::terms::OriginZone::In(name) => (name, false),
            magic_vocabulary::terms::OriginZone::NotIn(name) => (name, true),
        };
        let zone = Term::Val(Value::Sym(Self::zone_name(name)));
        if not_in {
            vec![
                Literal::Pos(Atom {
                    rel: datalog::CAST_FROM,
                    terms: vec![spell_term, Term::Var("CastFromZone")],
                }),
                Literal::Neg(Atom {
                    rel: datalog::CAST_FROM,
                    terms: vec![spell_term, zone],
                }),
            ]
        } else {
            vec![Literal::Pos(Atom {
                rel: datalog::CAST_FROM,
                terms: vec![spell_term, zone],
            })]
        }
    }

    #[must_use]
    pub(crate) fn cost_change_prefix(source_value: Value, on_battlefield: bool) -> Vec<Literal> {
        let rel = if on_battlefield {
            datalog::IN_ZONE
        } else {
            Self::ON_STACK
        };
        let terms = if on_battlefield {
            vec![
                Term::Val(source_value),
                Term::Val(Value::Sym(Self::zone_name(zones::ZoneName::Battlefield))),
                Term::Var("SrcOwner"),
            ]
        } else {
            vec![Term::Val(source_value)]
        };
        vec![Literal::Pos(Atom { rel, terms })]
    }

    #[must_use]
    pub(crate) fn cast_from_zone_name(
        answers: &rules::Rules,
        entity: Entity,
    ) -> Option<&'static str> {
        let (_, zone_name, _) = answers
            .zones
            .get(**answers.entities.get(entity).ok()?.get::<stack::CastFromZone>()?)
            .ok()?;
        Some(Self::zone_name(*zone_name))
    }
}

#[rustfmt::skip]
impl Solver {
    #[must_use]
    pub(crate) const fn zone_name(zone: zones::ZoneName) -> &'static str { magic_vocabulary::datalog::Symbols::zone(zone) }
}

impl Solver {
    pub(crate) fn controller_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        entity: bevy::prelude::Entity,
    ) {
        if let Some(controller) =
            answers.entities.get(entity).ok().and_then(|found| found.get::<cards::Controller>())
        {
            let _ = facts.add(
                datalog::CONTROLLER,
                vec![
                    Value::Entity(entity.to_bits()),
                    Value::Entity((***controller).to_bits()),
                ],
            );
        }
    }
}

impl Solver {
    pub(crate) fn holds_index(name: frogmyr::Rel) -> Option<usize> {
        let parsed: usize = name.strip_prefix("holds_")?.parse().ok()?;
        (Self::holds_name(parsed) == name).then_some(parsed)
    }
}

impl Solver {
    pub(crate) fn project_players(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        facts: &mut Facts,
        _modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
        let players_in_game = answers.rules.players_in_game(rules::Players::All, Some(viewer));
        for player in &players_in_game {
            let _ = facts.add(Self::PLAYER_FACT, vec![Value::Entity(player.to_bits())]);
        }
        for first in &players_in_game {
            for second in &players_in_game {
                if first != second {
                    let _ = facts.add(
                        Self::OPPONENT,
                        vec![
                            Value::Entity(first.to_bits()),
                            Value::Entity(second.to_bits()),
                        ],
                    );
                }
            }
        }
    }

    pub(crate) fn project_entity_facts(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        facts: &mut Facts,
        _modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
        for entity in Self::visible_entities(&answers.rules, viewer) {
            Self::entity_facts(&answers.rules, facts, entity);
        }
        for entity in answers.rules.entities.iter() {
            if entity.get::<players::Player>().is_some() {
                Self::designation_facts(&answers.rules, facts, entity.id());
            }
        }
    }

    pub(crate) fn project_has_facts(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        facts: &mut Facts,
        _modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
        for entity in Self::visible_entities(&answers.rules, viewer) {
            Self::has_facts(&answers.rules, facts, entity);
        }
    }

    pub(crate) fn project_activation_facts(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        facts: &mut Facts,
        _modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
        for entity in Self::visible_entities(&answers.rules, viewer) {
            Self::activation_facts(&answers.rules, facts, entity);
        }
    }

    pub(crate) fn project_stack_facts(
        answers: &datalog::Answers,
        viewer: players::PlayerId,
        facts: &mut Facts,
        _modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
        let players_in_game = answers.rules.players_in_game(rules::Players::All, Some(viewer));
        Self::stack_facts(&answers.rules, facts, &players_in_game);
    }

    pub(crate) fn project_zone_name(
        answers: &datalog::Answers,
        _viewer: players::PlayerId,
        facts: &mut Facts,
        _modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) {
        for (entity, zone, _owner) in answers.rules.zones.iter() {
            let _ = facts.add(
                Self::ZONE_NAME,
                vec![
                    Value::Entity(entity.to_bits()),
                    Value::Sym(Self::zone_name(*zone)),
                ],
            );
        }
    }
}

#[rustfmt::skip]
impl Solver {
    pub(crate) fn project_turn_facts(answers: &datalog::Answers, _viewer: players::PlayerId, facts: &mut Facts, _modifications: &rules::ModificationsCache<'_, '_, '_>) { Self::turn_facts(&answers.rules, facts); }
    pub(crate) fn project_history_facts(answers: &datalog::Answers, viewer: players::PlayerId, facts: &mut Facts, _modifications: &rules::ModificationsCache<'_, '_, '_>) { Self::history_facts(&answers.rules, viewer, facts); }
}

impl Solver {
    pub(crate) const DELVE_CARDS: actions::ChoiceId = actions::ChoiceId("702.66a/delve");
    pub(crate) const MAY_PAY_TAP: actions::ChoiceId = actions::ChoiceId("601.2h/may-pay-tap");

    pub(crate) fn payment_pick(
        spell: Entity,
        controller: players::PlayerId,
        kind: &stack::PaymentChoice,
        unpaid: &cards::Mana,
    ) -> Option<actions::PickChoice> {
        let stack::PaymentChoice { colors, with } = kind;
        let (id, filter, maximum) = if matches!(with, terms::CostPart::Exile { .. }) {
            Self::exile_pick(with, unpaid)?
        } else {
            Self::tap_pick(colors, with, unpaid)?
        };
        Some(actions::PickChoice {
            id,
            player: controller,
            source: Some(spell),
            among: actions::Candidates::Matching {
                filter,
                context: events::AbilityContext {
                    spell_or_ability: spell,
                },
                check: actions::CandidateCheck::None,
            },
            count: actions::Count::up_to(maximum),
            ordered: false,
        })
    }

    pub(crate) fn exile_pick(
        with: &terms::CostPart,
        unpaid: &cards::Mana,
    ) -> Option<(actions::ChoiceId, effects::Filter, u32)> {
        if unpaid.generic == 0 {
            return None;
        }
        let filter = effects::another(effects::in_zone(
            terms::OwnedZoneName::new(with.from_zone()).of(rules::YOU),
        )) & with.filter().cloned().unwrap_or_else(effects::permanent);
        Some((Self::DELVE_CARDS, filter, unpaid.generic))
    }

    pub(crate) fn tap_pick(
        colors: &[terms::Color],
        with: &terms::CostPart,
        unpaid: &cards::Mana,
    ) -> Option<(actions::ChoiceId, effects::Filter, u32)> {
        let maximum = Self::tap_maximum(colors, unpaid)?;
        let filter = Self::tap_filter(colors, with);
        Some((Self::MAY_PAY_TAP, filter, maximum))
    }

    pub(crate) fn tap_maximum(colors: &[terms::Color], unpaid: &cards::Mana) -> Option<u32> {
        if !colors.is_empty() {
            return Some(1);
        }
        (unpaid.generic > 0).then_some(unpaid.generic)
    }

    pub(crate) fn tap_filter(colors: &[terms::Color], with: &terms::CostPart) -> effects::Filter {
        let mut filter = effects::another(
            effects::permanent()
                & with.filter().cloned().unwrap_or_else(effects::permanent)
                & !effects::tapped()
                & effects::controlled_by(rules::YOU),
        );
        if let Some(any_color) = colors
            .iter()
            .map(|color| magic_vocabulary::card_text::color(*color))
            .reduce(|left, right| left | right)
        {
            filter = filter & any_color;
        }
        filter
    }
}

impl Solver {
    pub(crate) fn loyalty_fact(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {
        if let Some(loyalty) = answers.characteristics(entity, true).loyalty {
            let _ = facts.add(
                Self::CHARACTERISTIC,
                vec![
                    Value::Entity(entity.to_bits()),
                    Value::Sym("Loyalty"),
                    Value::Int(i64::from(loyalty)),
                ],
            );
        }
    }

    pub(crate) fn considered_loyalty_fact(facts: &mut Facts, card: Entity, loyalty: Option<u32>) {
        if let Some(loyalty) = loyalty {
            let _ = facts.add(
                Self::CONSIDERED_CHARACTERISTIC,
                vec![
                    Value::Entity(card.to_bits()),
                    Value::Sym("Loyalty"),
                    Value::Int(i64::from(loyalty)),
                ],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::ComponentIdentity;

    use std::collections::BTreeSet;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::datalog;
    use crate::datalog::Solver;
    use crate::datalog::traits::datalog_event::DatalogEvent;
    use crate::events;
    use crate::mana;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::LLANOWAR_ELVES;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::testing::WALKING_CORPSE;
    use bevy::prelude::Entity;
    use frogmyr::Facts;
    use frogmyr::Rel;
    use frogmyr::Term;
    use frogmyr::Value;

    #[test]
    fn test_usage() -> TestResult {
        assert_eq!(*datalog::VIOLATES, "violates");
        assert_eq!(*datalog::Solver::ZONE_NAME, "zone_name");
        assert_eq!(*datalog::Solver::SOURCE, "source");
        assert_eq!(*datalog::Solver::SOURCE_OF, "source_of");
        assert_eq!(*datalog::CONTROLLER, "controller");
        assert_eq!(*datalog::YOU_CONTROL, "you_control");
        assert_eq!(*datalog::Solver::OPPONENT, "opponent");
        assert_eq!(*datalog::Solver::PLAY_CANDIDATE, "play_candidate");
        assert_eq!(
            (events::Play::X.arg, events::Play::Y.arg),
            (
                rules::ArgRef::Arg(events::Play::CARD),
                rules::ArgRef::Arg(events::Play::PLAYER),
            )
        );
        assert_eq!(
            (events::DeclareBlocker::X.arg, events::DeclareBlocker::Y.arg),
            (
                rules::ArgRef::Arg(events::DeclareBlocker::BLOCKER),
                rules::ArgRef::Arg(events::DeclareBlocker::ATTACKER),
            )
        );
        assert_eq!(*datalog::HAS, "has");
        assert_eq!(*cards::Creature::ID, "creature");
        assert_eq!(*cards::OnBattlefield::ID, "on_battlefield");
        assert_eq!(*cards::Tapped::ID, "tapped");
        assert_eq!(*cards::SummoningSick::ID, "summoning_sick");
        assert_eq!(
            datalog::Solver::card_type_name(cards::CardType::Land),
            "Land"
        );
        assert_eq!(
            Solver::supertype_name(cards::Supertype::Legendary),
            "Legendary"
        );
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let facts = Solver::project_facts(answers, players::PlayerId(*p1));
            assert!(facts.contains(&datalog::Solver::OBJECT, &[Value::Entity(forest.to_bits())]));
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn projectors_emit_only_the_relations_they_claim() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, LLANOWAR_ELVES])
                .hand([FOREST, LIGHTNING_BOLT])
                .graveyard([WALKING_CORPSE])
                .mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [their_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bolt).targeting(their_bears)])?;
        game.read_rules(|answers, _legal| {
            let modifications = rules::ModificationsCache::new(&answers.rules);
            for projector in Solver::PROJECTORS {
                let mut facts = Facts::default();
                (projector.run)(answers, players::PlayerId(*p1), &mut facts, &modifications);
                for (relation, _tuple) in facts.iter() {
                    assert!(
                        projector.produces.contains(&relation),
                        "{} emitted unclaimed relation {relation:?}",
                        projector.name
                    );
                }
            }
            let made_up = Rel("made_up_relation");
            assert_eq!(
                Solver::project_facts_for(
                    answers,
                    players::PlayerId(*p1),
                    &BTreeSet::from([made_up]),
                ),
                Err(datalog::TranslationError::UnprojectedRelation(made_up))
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn loyalty_facts_name_the_planeswalkers_loyalty() -> TestResult {
        use crate::testing::SPACE_BELEREN;

        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([SPACE_BELEREN]), P2]);
        let [beleren] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPACE_BELEREN)?;
        game.pass_priority()?;
        let _ = game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            Solver::loyalty_fact(&answers.rules, &mut facts, *beleren);
            assert!(facts.contains(
                &Solver::CHARACTERISTIC,
                &[
                    Value::Entity(beleren.to_bits()),
                    Value::Sym("Loyalty"),
                    Value::Int(3),
                ]
            ));
        });
        let card = Entity::from_bits(7);
        let mut facts = Facts::default();
        Solver::considered_loyalty_fact(&mut facts, card, Some(3));
        assert!(facts.contains(
            &Solver::CONSIDERED_CHARACTERISTIC,
            &[
                Value::Entity(card.to_bits()),
                Value::Sym("Loyalty"),
                Value::Int(3)
            ]
        ));
        let mut facts = Facts::default();
        Solver::considered_loyalty_fact(&mut facts, card, None);
        assert_eq!(
            facts.matching(
                &Solver::CONSIDERED_CHARACTERISTIC,
                &[
                    Term::Val(Value::Entity(card.to_bits())),
                    Term::Val(Value::Sym("Loyalty")),
                    Term::Var("N"),
                ]
            ),
            Vec::<&Vec<Value>>::new()
        );
        Ok(())
    }
}
