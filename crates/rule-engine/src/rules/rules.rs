use std::collections::HashMap;

use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::resource::IsResource;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Entity, EntityRef, Query, Without};

use crate::abilities;
use crate::cards;
use crate::effects;
use crate::events;
use crate::history;
use crate::players;
use crate::rules;
use crate::stack;
use crate::turns;
use crate::zones;
use magic_vocabulary::logic::event_args::EventArgs;
use magic_vocabulary::logic::value_rule::ValueRule;
use magic_vocabulary::terms;

#[derive(SystemParam, Clone, Copy)]
pub struct Rules<'w, 's> {
    pub definitions: Query<'w, 's, &'static cards::CardDefinition>,
    pub effects: Query<'w, 's, &'static effects::ContinuousEffect>,
    pub entities: Query<'w, 's, EntityRef<'static>, Without<IsResource>>,
    pub turn_order: Query<'w, 's, &'static turns::TurnOrder>,
    pub state: Query<'w, 's, &'static turns::TurnState>,
    pub day_night: Query<'w, 's, &'static turns::DayNight>,
    pub zones: zones::ZoneLookup<'w, 's>,
    pub in_zone: Query<'w, 's, &'static zones::InZone>,
    pub static_sources: Query<
        'w,
        's,
        (
            Entity,
            &'static cards::CardDefinition,
            &'static zones::InZone,
        ),
        Without<cards::PhasedOut>,
    >,
    pub history: Query<'w, 's, &'static history::GameHistory>,
}

#[atomic_delegates]
impl Rules<'_, '_> {
    #[must_use]
    pub fn characteristics_in_form(
        &self,
        entity: Entity,
        look_back: bool,
        form: magic_vocabulary::terms::CastForm,
    ) -> cards::Characteristics {
    }

    #[must_use]
    pub fn characteristics(&self, entity: Entity, look_back: bool) -> cards::Characteristics {}

    #[must_use]
    pub fn form_of(&self, entity: Entity) -> magic_vocabulary::terms::CastForm {}

    #[must_use]
    pub fn cast_keywords(&self, spell: Entity) -> Vec<magic_vocabulary::logic::Keyword> {}

    #[must_use]
    pub fn announced_form(&self, entity: Entity) -> magic_vocabulary::terms::CastForm {}

    #[must_use]
    pub fn usable_alternative_costs(
        &self,
        spell: Entity,
        caster: players::PlayerId,
    ) -> Vec<magic_vocabulary::terms::ActionCost> {
    }

    #[must_use]
    pub fn alternative_cast_costs(
        &self,
        spell: Entity,
        zone: magic_vocabulary::terms::ZoneName,
    ) -> Vec<magic_vocabulary::terms::ActionCost> {
    }

    #[must_use]
    pub fn additional_cast_costs(&self, spell: Entity) -> Vec<magic_vocabulary::terms::ActionCost> {
    }

    #[must_use]
    pub fn mode_count(
        &self,
        spell: Entity,
        modes: &magic_vocabulary::terms::Modes,
    ) -> magic_vocabulary::terms::ModeCount {
    }

    #[must_use]
    pub fn normal_zone_permission(&self, spell: Entity, caster: players::PlayerId) -> bool {}

    #[must_use]
    pub fn characteristic_amount<E: magic_vocabulary::logic::event::Event>(
        &self,
        amount: terms::CharacteristicOf,
        event: &E,
        source: Entity,
    ) -> u32 {
    }

    #[must_use]
    pub fn eval_with_proposal<E: magic_vocabulary::logic::event::Event>(
        &self,
        condition: &rules::Condition,
        event: &E,
        viewpoint: Option<Entity>,
        proposal: Option<&HashMap<Entity, u32>>,
        look_back: bool,
    ) -> bool {
    }

    #[must_use]
    pub fn replacements<E: magic_vocabulary::logic::event::Event>(
        &self,
        event: &E,
    ) -> Vec<(rules::ReplacementInstance, rules::ReplacementOutcome)> {
    }

    #[must_use]
    pub fn replaced<E: magic_vocabulary::logic::event::Event>(
        &self,
        result: rules::ResultId,
        event: &E,
    ) -> Option<rules::Then> {
    }

    #[must_use]
    pub fn hooks<E: magic_vocabulary::logic::event::Event>(
        &self,
        event: &E,
    ) -> Vec<(rules::Then, Option<rules::EventId>)> {
    }

    #[must_use]
    pub fn affected_player<E: magic_vocabulary::logic::event::Event>(
        &self,
        event: &E,
    ) -> Option<players::PlayerId> {
    }

    #[must_use]
    pub fn value<V: ValueRule>(&self, entity: Entity) -> rules::Limit {}

    #[must_use]
    pub fn defines<
        D: magic_vocabulary::logic::RoleSet,
        E: magic_vocabulary::logic::event::Event,
    >(
        &self,
        definition: &rules::Definition<D>,
        event: &E,
    ) -> bool {
    }

    #[must_use]
    pub fn resolve<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        reference: impl Into<rules::ArgRef>,
        event: &E,
    ) -> Option<rules::ArgValue> {
    }

    #[must_use]
    pub fn gift_recipient<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        event: &E,
    ) -> Option<rules::ArgValue> {
    }

    #[must_use]
    pub fn chosen_target_player<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        index: u32,
        event: &E,
    ) -> Option<rules::ArgValue> {
    }

    #[must_use]
    pub fn exiled_by_pair<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        event: &E,
    ) -> Option<rules::ArgValue> {
    }

    #[must_use]
    pub fn resolve_new_object_in<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        object: rules::ArgId,
        zone: rules::ArgId,
        event: &E,
    ) -> Option<rules::ArgValue> {
    }

    #[must_use]
    pub fn resolve_top_card_of_library<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        player: terms::ArgId,
        event: &E,
    ) -> Option<rules::ArgValue> {
    }

    #[must_use]
    pub fn players_in_game(
        &self,
        set: rules::Players,
        you: Option<players::PlayerId>,
    ) -> Vec<players::PlayerId> {
    }

    #[must_use]
    pub fn has_mana_source(&self, player: players::PlayerId) -> bool {}

    #[must_use]
    pub fn continuous_abilities(&self, entity: Entity) -> Vec<abilities::Continuous> {}

    #[must_use]
    pub fn target_required(
        &self,
        requirement: &effects::Target,
        spell: Entity,
        caster: players::PlayerId,
        paid_alternative: stack::PaidAlternative,
        paid_additional: stack::PaidAdditional<'_>,
    ) -> bool {
    }

    #[must_use]
    pub fn requirement_holds(
        &self,
        condition: &rules::Condition,
        spell: Entity,
        caster: players::PlayerId,
        paid_alternative: stack::PaidAlternative,
        paid_additional: stack::PaidAdditional<'_>,
    ) -> bool {
    }
}

impl Rules<'_, '_> {
    #[must_use]
    pub fn functions_in_zone(
        &self,
        ability: &terms::Continuous,
        in_zone: Entity,
        default: &[terms::ZoneName],
    ) -> bool {
        if let Some(zone) = ability.functions_in {
            return self.zones.contains(zone, in_zone);
        }
        default.iter().any(|zone| self.zones.contains(*zone, in_zone))
    }

    #[must_use]
    pub fn announced_form_usable(
        &self,
        spell: Entity,
        caster: players::PlayerId,
        form: magic_vocabulary::terms::CastForm,
    ) -> bool {
        match form {
            magic_vocabulary::terms::CastForm::Normal => self.normal_zone_permission(spell, caster),
            magic_vocabulary::terms::CastForm::Alternative(keyword, _)
            | magic_vocabulary::terms::CastForm::Bestowed(keyword)
            | magic_vocabulary::terms::CastForm::BackFace(keyword)
            | magic_vocabulary::terms::CastForm::Prototype(keyword)
            | magic_vocabulary::terms::CastForm::Mutating(keyword) => self
                .usable_alternative_costs(spell, caster)
                .iter()
                .any(|alternative| alternative.id == keyword),
            magic_vocabulary::terms::CastForm::FaceDown(keyword) => {
                self.definitions.get(spell).is_ok_and(|definition| {
                    definition.face_down_ability(keyword).is_some()
                        && (self.normal_zone_permission(spell, caster)
                            || self.waived(
                                &events::Cast { spell, caster },
                                rules::Target::Restriction(events::cast::NOT_IN_HAND),
                                false,
                                None,
                            ))
                })
            }
            magic_vocabulary::terms::CastForm::SplitHalf(face) => {
                self.split_half_usable(spell, caster, face)
            }
            magic_vocabulary::terms::CastForm::Fused => self.fused_usable(spell, caster),
        }
    }

    #[must_use]
    pub fn triggered_ability_functions_in_zone(
        &self,
        ability: &abilities::TriggeredAbility,
        source: Entity,
    ) -> bool {
        let source_zone = self
            .entities
            .get(source)
            .ok()
            .and_then(|found| found.get::<zones::InZone>())
            .map(|in_zone| **in_zone);
        if ability.functions_in.is_none()
            && source_zone.is_some_and(|zone| self.zones.contains(terms::ZoneName::Exile, zone))
            && matches!(&ability.event, abilities::TriggerEvent::Provided { subject, .. } if subject.mentions_linked(magic_vocabulary::keywords::haunt::HAUNTING, terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY)))
        {
            return true;
        }
        ability.functions_in.map_or_else(
            || {
                source_zone.is_none_or(|in_zone| {
                    self.zones.contains(terms::ZoneName::Battlefield, in_zone)
                        || self.zones.contains(terms::ZoneName::Stack, in_zone)
                })
            },
            |zone| source_zone.is_some_and(|in_zone| self.zones.contains(zone, in_zone)),
        )
    }
}

#[rustfmt::skip]
impl Rules<'_, '_> {
    #[must_use]
    pub fn activated_abilities(&self, entity: Entity) -> Vec<terms::ActivatedAbility> { self.characteristics(entity, false).activated_abilities }

    #[must_use]
    pub fn changes(&self, entity: Entity, target: rules::Target) -> Vec<rules::Change> { self.changes_among(entity, &self.mods(entity), target) }

    #[must_use]
    pub fn performs<E: magic_vocabulary::logic::event::Event>(&self, event: &E) -> bool { self.performs_with_modifications(event, &rules::ModificationsCache::new(self)) }

    #[must_use]
    pub fn eval<E: magic_vocabulary::logic::event::Event>(&self, condition: &rules::Condition, event: &E, viewpoint: Option<Entity>) -> bool { self.eval_with_proposal(condition, event, viewpoint, None, false) }

    #[must_use]
    pub fn required<E: magic_vocabulary::logic::event::Event>(&self, entity: Entity) -> bool {
        self.changes(entity, rules::Target::event::<E>()).contains(&rules::Change::Must)
    }

}

impl Rules<'_, '_> {
    #[must_use]
    pub fn must_block_attacker(&self, entity: Entity) -> Option<Entity> {
        let changes = self.changes(entity, rules::Target::event::<events::DeclareBlocker>());
        changes.into_iter().find_map(|change| match change {
            rules::Change::MustBlock {
                attacker: rules::ArgRef::Entity(attacker),
            } => Some(attacker),
            _ => None,
        })
    }

    #[must_use]
    pub fn zone_entity<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        zone: terms::Zone,
        _event: &E,
        owner: players::PlayerId,
    ) -> Option<Entity> {
        match zone {
            terms::Zone::Battlefield { .. } => self.zones.find(terms::ZoneName::Battlefield, None),
            terms::Zone::Owned { name, .. } => {
                self.zones.find(terms::ZoneName::from(name), Some(owner))
            }
            terms::Zone::Exile => self.zones.find(terms::ZoneName::Exile, None),
            terms::Zone::Stack => self.zones.find(terms::ZoneName::from(zone), None),
        }
    }

    pub(crate) fn resolve_entity_value(&self, entity: Entity) -> rules::ArgValue {
        let is_player =
            self.entities.get(entity).is_ok_and(|found| found.get::<players::Player>().is_some());
        if is_player {
            rules::ArgValue::Player(players::PlayerId(entity))
        } else {
            rules::ArgValue::Entity(entity)
        }
    }

    pub(crate) fn resolve_trigger_arg<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        id: terms::ArgId,
        event: &E,
    ) -> Option<rules::ArgValue> {
        let from_snapshot = || {
            event
                .arg(events::AbilityContext::SPELL_OR_ABILITY)
                .and_then(|value| value.entity())
                .and_then(|ability| self.entities.get(ability).ok())
                .and_then(|ability| ability.get::<stack::AbilityOnStack>()?.event_args.arg(id))
        };
        (E::args() == events::AbilityContext::args()).then(from_snapshot).map_or_else(
            || event.arg(id).or_else(from_snapshot),
            |value| value.or_else(|| event.arg(id)),
        )
    }
}

#[rustfmt::skip]
impl Rules<'_, '_> {
    #[must_use]
    pub(crate) fn eval_for_trigger<E: magic_vocabulary::logic::event::Event>(&self, condition: &rules::Condition, event: &E, viewpoint: Option<Entity>) -> bool { self.eval_with_proposal(condition, event, viewpoint, None, true) }

    #[must_use]
    pub(crate) fn mods(&self, entity: Entity) -> Vec<effects::Modification> { self.mods_with_statics(entity, &self.functioning_static_changes()) }

    #[must_use]
    pub(crate) fn eval_zone_is(&self, zone: zones::ZoneName, viewpoint: Option<Entity>) -> bool { viewpoint.is_some_and(|subject| self.zones.contains(zone, subject)) }

    #[must_use]
    pub(crate) fn eval_day_night(&self, day_night: turns::DayNight) -> bool { self.day_night.single().is_ok_and(|current| *current == day_night) }

}

#[atomic_delegates]
impl Rules<'_, '_> {
    #[must_use]
    pub(crate) fn required_attack(&self, entity: Entity) -> bool {}

    #[must_use]
    pub(crate) fn granted_keywords(&self, spell: Entity) -> Vec<magic_vocabulary::logic::Keyword> {}

    pub(crate) fn chosen_variable(
        &self,
        variable: terms::VariableName,
        comparison: &rules::Comparison,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    #[must_use]
    pub(crate) fn paid_additional_cost(
        &self,
        id: terms::KeywordId,
        instance: u32,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    #[must_use]
    pub(crate) fn entering_choice_count(
        &self,
        id: terms::KeywordId,
        instance: u32,
        viewpoint: Option<Entity>,
    ) -> u32 {
    }

    #[must_use]
    pub(crate) fn is_on_stack(&self, entity: Entity) -> bool {}

    #[must_use]
    pub(crate) fn has_plain_banding(&self, creature: Entity) -> bool {}

    pub(crate) fn matches_banding_quality(
        &self,
        quality: &magic_vocabulary::logic::Filter,
        holder: Entity,
        candidate: Entity,
    ) -> bool {
    }

    #[must_use]
    pub(crate) fn skips_split_cast_restriction(
        &self,
        target: rules::Target,
        change: &rules::Change,
        holder: rules::ArgRef,
        entity: Entity,
    ) -> bool {
    }

    #[must_use]
    pub(crate) fn bracketed_text_removed(&self, source: Entity) -> bool {}

    #[must_use]
    pub(crate) fn paid_alternative_cost(
        &self,
        id: terms::KeywordId,
        instance: u32,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    #[must_use]
    pub(crate) fn was_cast_from(&self, zone: terms::ZoneName, viewpoint: Option<Entity>) -> bool {}

    #[must_use]
    pub(crate) fn visible_entities(&self, viewer: players::PlayerId) -> Vec<Entity> {}

    #[must_use]
    pub(crate) fn split_half_usable(
        &self,
        spell: Entity,
        caster: players::PlayerId,
        face: magic_vocabulary::terms::Face,
    ) -> bool {
    }

    #[must_use]
    pub(crate) fn fused_usable(&self, spell: Entity, caster: players::PlayerId) -> bool {}

    pub(crate) fn base_restrictions<E: magic_vocabulary::logic::event::Event>()
    -> Vec<rules::Restriction> {
    }

    pub(crate) fn base_hook_restrictions<E: magic_vocabulary::logic::hook_event::HookEvent>()
    -> Vec<rules::Restriction> {
    }

    #[must_use]
    pub(crate) fn holder_changes<E: magic_vocabulary::logic::event::Event>(
        &self,
        event: &E,
        target: rules::Target,
    ) -> Vec<rules::Change> {
    }

    #[must_use]
    pub(crate) fn consulted_entities<E: magic_vocabulary::logic::event::Event>(
        &self,
        event: &E,
    ) -> Vec<(rules::ArgRef, Entity)> {
    }

    pub(crate) fn eval_has(
        &self,
        component: &rules::ComponentRef,
        viewpoint: Option<Entity>,
        look_back: bool,
    ) -> bool {
    }

    pub(crate) fn eval_has_keyword(
        &self,
        id: terms::KeywordId,
        viewpoint: Option<Entity>,
        look_back: bool,
    ) -> bool {
    }

    pub(crate) fn eval_face_is(&self, face: terms::Face, viewpoint: Option<Entity>) -> bool {}

    pub(crate) fn eval_has_designation(
        &self,
        designation: terms::Designation,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_name_is(&self, name: &terms::CardName, viewpoint: Option<Entity>) -> bool {}

    pub(crate) fn eval_is_lit_up_on<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        amount: terms::ArgId,
        reference: rules::ArgRef,
        event: &E,
    ) -> bool {
    }

    pub(crate) fn eval_same_name_as<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        reference: rules::ArgRef,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_chosen_name_of<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        reference: rules::ArgRef,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_points_to<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        component: &rules::ComponentRef,
        reference: rules::ArgRef,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_linked_to<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        designation: terms::Designation,
        reference: rules::ArgRef,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_card_type(
        &self,
        card: cards::CardType,
        viewpoint: Option<Entity>,
        look_back: bool,
    ) -> bool {
    }

    pub(crate) fn eval_color(
        &self,
        color: cards::Color,
        viewpoint: Option<Entity>,
        look_back: bool,
    ) -> bool {
    }

    pub(crate) fn eval_subtype(
        &self,
        subtype: cards::SubtypeId,
        viewpoint: Option<Entity>,
        look_back: bool,
    ) -> bool {
    }

    pub(crate) fn eval_supertype(
        &self,
        supertype: cards::Supertype,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_spell(&self, viewpoint: Option<Entity>) -> bool {}

    pub(crate) fn eval_stack_empty(&self) -> bool {}

    pub(crate) fn eval_could_begin_to_cast<E: magic_vocabulary::logic::event::Event>(
        &self,
        event: &E,
        viewpoint: Option<Entity>,
        look_back: bool,
    ) -> bool {
    }

    pub(crate) fn eval_controlled_by<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        set: rules::Players,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_is_one_of_these_players<
        E: magic_vocabulary::logic::event_args::EventArgs,
    >(
        &self,
        set: rules::Players,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_enchanted<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_owned_by<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        set: rules::Players,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_characteristic<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        characteristic: rules::Characteristic,
        comparison: rules::Comparison,
        event: &E,
        viewpoint: Option<Entity>,
        look_back: bool,
    ) -> bool {
    }

    pub(crate) fn eval_player_value<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        quantity: rules::PlayerQuantity,
        comparison: &rules::Comparison,
        event: &E,
        viewpoint: Option<Entity>,
        look_back: bool,
    ) -> bool {
    }

    pub(crate) fn player_value(
        &self,
        quantity: rules::PlayerQuantity,
        subject: Entity,
        look_back: bool,
    ) -> Option<i32> {
    }

    pub(crate) fn eval_in_zone<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        zone: zones::ZoneName,
        reference: rules::ArgRef,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_in_zone_of<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        zone: zones::ZoneName,
        players: rules::Players,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_land_play_available<E: magic_vocabulary::logic::event_args::EventArgs>(
        &self,
        who: rules::ArgRef,
        event: &E,
    ) -> bool {
    }

    pub(crate) fn eval_count_of<E: magic_vocabulary::logic::event::Event>(
        &self,
        filter: &rules::Condition,
        comparison: &rules::Comparison,
        event: &E,
    ) -> bool {
    }

    pub(crate) fn eval_defines<E: magic_vocabulary::logic::event::Event>(
        &self,
        named: &magic_vocabulary::logic::DefinitionRef,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_each_assigned<E: magic_vocabulary::logic::event::Event>(
        &self,
        filter: &rules::Condition,
        definition: &magic_vocabulary::logic::DefinitionRef,
        event: &E,
        proposal: Option<&HashMap<Entity, u32>>,
    ) -> bool {
    }

    pub(crate) fn eval_each<E: magic_vocabulary::logic::event::Event>(
        &self,
        set: rules::Players,
        inner: &rules::Condition,
        event: &E,
    ) -> bool {
    }

    pub(crate) fn eval_event_is<E: magic_vocabulary::logic::event::Event>(
        &self,
        id: rules::EventId,
        holder: rules::ArgRef,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_any_player<E: magic_vocabulary::logic::event::Event>(
        &self,
        set: rules::Players,
        inner: &rules::Condition,
        event: &E,
    ) -> bool {
    }

    pub(crate) fn eval_happened<E: magic_vocabulary::logic::event::Event>(
        &self,
        pattern: &rules::EventPattern,
        window: rules::Window,
        event: &E,
        viewpoint: Option<bevy::prelude::Entity>,
    ) -> bool {
    }

    pub(crate) fn happened_count<E: magic_vocabulary::logic::event::Event>(
        &self,
        pattern: &rules::EventPattern,
        window: rules::Window,
        event: &E,
        viewpoint: Option<bevy::prelude::Entity>,
        before: Option<u32>,
    ) -> Option<i32> {
    }

    pub(crate) fn spell_cast_seq(
        &self,
        history: &history::GameHistory,
        spell: Entity,
    ) -> Option<u32> {
    }

    pub(crate) fn eval_this_way<E: magic_vocabulary::logic::event::Event>(
        &self,
        event: &E,
    ) -> bool {
    }

    pub(crate) fn spell_entity<E: magic_vocabulary::logic::event::Event>(
        &self,
        event: &E,
    ) -> Option<Entity> {
    }

    pub(crate) fn snapshot_subject(
        &self,
        provided: &terms::ProvidedEvent,
        history: &history::GameHistory,
        event_id: terms::EventId,
        seq: u32,
        subject: Entity,
        you: Option<players::PlayerId>,
        spell: Option<Entity>,
    ) -> terms::ProvidedEvent {
    }

    pub(crate) fn rewrite_snapshot(
        &self,
        condition: &rules::Condition,
        rows: &[&history::WasRow],
        you: Option<players::PlayerId>,
        seq: u32,
        subject: Entity,
        spell: Option<Entity>,
    ) -> rules::Condition {
    }

    pub(crate) fn expand_defines_and_cause(
        &self,
        condition: &rules::Condition,
        history: &history::GameHistory,
        seq: u32,
    ) -> rules::Condition {
    }

    pub(crate) fn died_count<E: magic_vocabulary::logic::event::Event>(
        &self,
        history: &history::GameHistory,
        subject: &magic_vocabulary::logic::Filter,
        event: &E,
        current: u32,
        window_start: u32,
        spans_turns: bool,
        before: u32,
    ) -> i32 {
    }

    pub(crate) fn delegated_pattern(
        provided: &magic_vocabulary::terms::ProvidedEvent,
    ) -> Option<rules::EventPattern> {
    }

    pub(crate) fn deal_damage_source_rows(&self, entity: Entity) -> Vec<history::WasRow> {}

    pub(crate) fn eval_activation_condition<E: magic_vocabulary::logic::event::Event>(
        &self,
        condition: &rules::Condition,
        event: &E,
        viewpoint: Option<Entity>,
    ) -> bool {
    }

    pub(crate) fn eval_count_condition<E: magic_vocabulary::logic::event::Event>(
        &self,
        condition: &rules::Condition,
        event: &E,
        viewpoint: Option<Entity>,
        look_back: bool,
    ) -> bool {
    }

    pub(crate) fn mods_with_statics(
        &self,
        entity: Entity,
        functioning: &[rules::FunctioningStaticChange],
    ) -> Vec<effects::Modification> {
    }

    pub(crate) fn changes_among(
        &self,
        entity: Entity,
        modifications: &[effects::Modification],
        target: rules::Target,
    ) -> Vec<rules::Change> {
    }

    pub(crate) fn replacement_source(
        &self,
        used: &[(Entity, rules::Change)],
        change: &rules::Change,
        target: rules::Target,
        affected: Entity,
    ) -> Option<Entity> {
    }

    #[must_use]
    pub(crate) fn performs_with_modifications<E: magic_vocabulary::logic::event::Event>(
        &self,
        event: &E,
        modifications: &rules::ModificationsCache<'_, '_, '_>,
    ) -> bool {
    }

    pub(crate) fn functioning_static_changes(&self) -> Vec<rules::FunctioningStaticChange> {}

    pub(crate) fn static_changes(
        &self,
        entity: Entity,
        functioning: &[rules::FunctioningStaticChange],
    ) -> Vec<rules::RuleChange> {
    }

    pub(crate) fn remaining_toughness(&self, subject: Entity, look_back: bool) -> u32 {}

    #[must_use]
    pub(crate) fn special_action_move(
        &self,
        card: Entity,
        player: players::PlayerId,
        cause: rules::EventId,
        keyword: magic_vocabulary::terms::KeywordId,
    ) -> Option<rules::SpecialActionMove> {
    }

    pub(crate) fn waived<E: magic_vocabulary::logic::event::Event>(
        &self,
        event: &E,
        target: rules::Target,
        unwaivable: bool,
        proposal: Option<&HashMap<Entity, u32>>,
    ) -> bool {
    }
}

#[cfg(test)]
mod tests {
    use crate::RESOLUTION_CAUSE;
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::LIBRARY;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::logic::event::Event;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).library([GRIZZLY_BEARS]),
            P2.battlefield([FELIDAR_SOVEREIGN]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [sovereign] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FELIDAR_SOVEREIGN)?;
        let [library_bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        let damage = events::DealDamage {
            source: *bears,
            recipient: *p2.id,
            amount: 3,
            cause: RESOLUTION_CAUSE,
        };
        let library_damage = events::DealDamage {
            source: *library_bears,
            recipient: *p2.id,
            amount: 3,
            cause: RESOLUTION_CAUSE,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(answers.performs(&events::Tap {
                    permanent: *bears,
                    cause: events::Attack::ID,
                }));
                assert!(!answers.performs(&events::Tap {
                    permanent: *sovereign,
                    cause: events::Attack::ID,
                }));
                assert_eq!(
                    answers.resolve(events::DealDamage::SOURCE.controller(), &damage),
                    Some(rules::ArgValue::Player(p1.id))
                );
                assert_eq!(
                    answers.resolve(events::DealDamage::RECIPIENT.controller(), &damage),
                    Some(rules::ArgValue::Player(p2.id))
                );
                assert_eq!(
                    answers.resolve(rules::ArgRef::Arg(events::DealDamage::AMOUNT), &damage),
                    Some(rules::ArgValue::Amount(3))
                );
                assert_eq!(
                    answers.resolve(events::DealDamage::SOURCE.controller(), &library_damage),
                    Some(rules::ArgValue::Player(p1.id))
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn functions_in_zone_reads_the_stated_zone() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([
            P1.graveyard([STINKWEED_IMP]).battlefield([GRIZZLY_BEARS]),
            P2,
        ]);
        let graveyard = game.zone_entity(p1, GRAVEYARD).unwrap();
        let battlefield = game.zone_entity(p1, BATTLEFIELD).unwrap();
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let imp = (magic_vocabulary::testing::STINKWEED_IMP.definition)();
                let keyword_abilities = imp.keyword_continuous_abilities();
                let dredge = imp
                    .continuous_abilities()
                    .chain(keyword_abilities.iter())
                    .find(|ability| ability.functions_in.is_some())
                    .expect("dredge states its zone");
                assert!(answers.functions_in_zone(dredge, graveyard, &[]));
                assert!(!answers.functions_in_zone(
                    dredge,
                    battlefield,
                    &[magic_vocabulary::terms::ZoneName::Battlefield]
                ));
                let mut plain = dredge.clone();
                plain.functions_in = None;
                assert!(!answers.functions_in_zone(
                    &plain,
                    graveyard,
                    &[magic_vocabulary::terms::ZoneName::Battlefield]
                ));
                assert!(answers.functions_in_zone(
                    &plain,
                    battlefield,
                    &[magic_vocabulary::terms::ZoneName::Battlefield]
                ));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn required_holds_for_must_and_fails_otherwise() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([TEST_RULE_WAIVER, GRIZZLY_BEARS]), P2]);
        let [waiver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RULE_WAIVER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(answers.required::<TestRule>(*waiver));
                assert!(!answers.required::<TestRule>(*bears));
            })
            .unwrap();
        Ok(())
    }
}
