use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::events;
use crate::players;
use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub struct EffectPerformer;

#[atomic_delegates]
impl EffectPerformer {
    #[must_use]
    pub fn perform<E: Event>(
        &self,
        effect: &logic::Effect,
        context: &rules::EffectContext<'_, E>,
    ) -> Vec<rules::EffectOutput> {
    }

    pub fn perform_and_write<E: Event>(
        &self,
        effect: &logic::Effect,
        context: &rules::EffectContext<'_, E>,
        commands: &mut bevy::prelude::Commands,
        applied: &[rules::ReplacementInstance],
    ) {
    }
}

impl EffectPerformer {
    #[must_use]
    pub(crate) fn perform_for_each_kind<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
    ) -> Option<Vec<rules::EffectOutput>> {
        match kind {
            terms::EffectKind::ForEachPlayers { players, effect } => {
                Some(self.perform_for_each(*players, effect, context))
            }
            terms::EffectKind::ForEachObjects { filter, effect } => {
                Some(self.perform_for_each_objects(filter, effect, context))
            }
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn can_perform<E: Event>(
        &self,
        effect: &logic::Effect,
        payer: players::PlayerId,
        context: &rules::EffectContext<'_, E>,
    ) -> bool {
        match &effect.kind {
            terms::EffectKind::Pay(scaled) => self.can_pay(scaled, payer, context),
            _ => !self.perform(effect, context).is_empty(),
        }
    }

    #[must_use]
    pub(crate) fn amount_reads_total(amount: &terms::Amount) -> bool {
        match amount {
            terms::Amount::LifeLostByPreviousEffect => true,
            terms::Amount::Minus(first, second) => {
                Self::amount_reads_total(first) || Self::amount_reads_total(second)
            }
            terms::Amount::Times(_, scaled) => Self::amount_reads_total(scaled),
            _ => false,
        }
    }

    #[must_use]
    pub(crate) const fn names_players_for_an_object_verb(effect: &logic::Effect) -> bool {
        let affected_is_players = matches!(effect.affected, Some(terms::Subject::Each(_)));
        let kind_is_for_an_object = matches!(
            effect.kind,
            terms::EffectKind::Destroy
                | terms::EffectKind::Exile
                | terms::EffectKind::Tap
                | terms::EffectKind::Untap
                | terms::EffectKind::PhaseOut
                | terms::EffectKind::PhaseIn
                | terms::EffectKind::Counter
                | terms::EffectKind::Regenerate
                | terms::EffectKind::Transform
                | terms::EffectKind::Convert
                | terms::EffectKind::TurnFaceDown(_)
                | terms::EffectKind::DoublePower
                | terms::EffectKind::RemoveAllDamage
                | terms::EffectKind::CopyCard
                | terms::EffectKind::CastWithoutPaying
        );
        affected_is_players && kind_is_for_an_object
    }

    #[must_use]
    pub(crate) fn kind_reads_total(&self, kind: &terms::EffectKind) -> bool {
        match kind {
            terms::EffectKind::Damage(amount)
            | terms::EffectKind::Draw(amount)
            | terms::EffectKind::Mill(amount)
            | terms::EffectKind::LoseLife(amount)
            | terms::EffectKind::GainLife(amount)
            | terms::EffectKind::IncreaseSpeed(amount)
            | terms::EffectKind::Discard(amount)
            | terms::EffectKind::PutCounters { amount, .. }
            | terms::EffectKind::RemoveCounters { amount, .. }
            | terms::EffectKind::MoveCounters { amount, .. } => Self::amount_reads_total(amount),
            terms::EffectKind::CreateTokens { count, .. }
            | terms::EffectKind::CreateCopyTokens { count, .. }
            | terms::EffectKind::CopySpell { count, .. }
            | terms::EffectKind::Sacrifice { count, .. }
            | terms::EffectKind::Choose { count, .. } => Self::amount_reads_total(count),
            terms::EffectKind::ModifyPowerToughness { power, toughness } => {
                Self::amount_reads_total(power) || Self::amount_reads_total(toughness)
            }
            terms::EffectKind::Pay(scaled) => Self::amount_reads_total(&scaled.times),
            terms::EffectKind::Search { count, then, .. } => {
                Self::amount_reads_total(count)
                    || then.as_deref().is_some_and(|effect| self.reads_total_lost(effect))
            }
            terms::EffectKind::Each(_, inner) => self.kind_reads_total(inner),
            terms::EffectKind::ForEachPlayers { effect, .. }
            | terms::EffectKind::ForEachObjects { effect, .. } => self.reads_total_lost(effect),
            terms::EffectKind::Conditional {
                then, otherwise, ..
            } => self.kind_reads_total(then) || self.kind_reads_total(otherwise),
            terms::EffectKind::MayOrElse { then, otherwise } => {
                self.reads_total_lost(then) || self.reads_total_lost(otherwise)
            }
            _ => false,
        }
    }
}

#[atomic_delegates]
impl EffectPerformer {
    #[must_use]
    pub(crate) fn resolve_effect_inputs<E: Event>(
        &self,
        effect: &logic::Effect,
        context: &rules::EffectContext<'_, E>,
    ) -> (Vec<players::PlayerId>, Option<Entity>, Option<Entity>) {
    }

    #[must_use]
    pub(crate) fn modification_outputs(
        &self,
        modification: &terms::Modification,
        duration: terms::Duration,
        affected: &[players::PlayerId],
        cause: rules::EventId,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn attacking_player<E: Event>(
        &self,
        reference: &terms::ArgRef,
        context: &rules::EffectContext<'_, E>,
    ) -> Option<players::PlayerId> {
    }

    #[must_use]
    pub(crate) fn perform_for_each<E: Event>(
        &self,
        players: logic::Players,
        effect: &logic::Effect,
        context: &rules::EffectContext<'_, E>,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn group_objects<E: Event>(
        &self,
        filter: &logic::Filter,
        context: &rules::EffectContext<'_, E>,
    ) -> Vec<bevy::prelude::Entity> {
    }

    #[must_use]
    pub(crate) fn perform_for_each_objects<E: Event>(
        &self,
        filter: &logic::Filter,
        effect: &logic::Effect,
        context: &rules::EffectContext<'_, E>,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_attach_effect<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        object: Option<Entity>,
        cause: rules::EventId,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_detach_effect<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        object: Option<Entity>,
        cause: rules::EventId,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_exchange_effect<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        object: Option<Entity>,
        cause: rules::EventId,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn kind_and_targets<E: Event>(
        &self,
        kind: terms::EffectKind,
        effect: &logic::Effect,
        context: &rules::EffectContext<'_, E>,
        permanent_target: Option<Entity>,
    ) -> Option<(terms::EffectKind, Vec<Option<Entity>>)> {
    }

    #[must_use]
    pub(crate) fn perform_choose_effect<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        affected: &[players::PlayerId],
        may: Option<terms::Subject>,
        cause: rules::EventId,
        amount: impl Fn(terms::Amount) -> u32,
        then: Option<&logic::Effect>,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn reads_total_lost(&self, effect: &logic::Effect) -> bool {}

    #[must_use]
    pub(crate) fn perform_life_effects<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        affected: &[players::PlayerId],
        cause: rules::EventId,
        amount: impl Fn(terms::Amount) -> u32,
        then: Option<&logic::Effect>,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_card_effects<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        affected: &[players::PlayerId],
        permanent_target: Option<Entity>,
        may: Option<terms::Subject>,
        cause: rules::EventId,
        amount: impl Fn(terms::Amount) -> u32,
        then: Option<&logic::Effect>,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_permanent_effects<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        permanent_target: Option<Entity>,
        cause: rules::EventId,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_shuffle_effects<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        affected: &[players::PlayerId],
        object: Option<bevy::prelude::Entity>,
        kind: &terms::EffectKind,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_counter_effects<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        affected: &[players::PlayerId],
        recipient: Option<Entity>,
        cause: rules::EventId,
        amount: impl Fn(terms::Amount) -> u32,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_reference_effects<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        cause: rules::EventId,
        then: Option<&logic::Effect>,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn exile_move<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        target: Entity,
        from: Entity,
        to: Entity,
        cause: rules::EventId,
        then: Option<&logic::Effect>,
    ) -> events::MoveToZone {
    }

    #[must_use]
    pub(crate) fn bind_each_player(
        &self,
        effect: &logic::Effect,
        player: players::PlayerId,
    ) -> logic::Effect {
    }

    #[must_use]
    pub(crate) fn bind_each_object(
        &self,
        effect: &logic::Effect,
        object: bevy::prelude::Entity,
    ) -> logic::Effect {
    }

    #[must_use]
    pub(crate) fn bind_each_object_kind(
        &self,
        kind: &terms::EffectKind,
        object: bevy::prelude::Entity,
    ) -> terms::EffectKind {
    }

    #[must_use]
    pub(crate) fn bind_each_object_condition(
        &self,
        condition: &logic::Condition,
        object: bevy::prelude::Entity,
    ) -> logic::Condition {
    }

    #[must_use]
    pub(crate) fn bind_each_kind(
        &self,
        kind: &terms::EffectKind,
        player: players::PlayerId,
    ) -> terms::EffectKind {
    }

    #[must_use]
    pub(crate) fn bind_each_condition(
        &self,
        condition: &logic::Condition,
        player: players::PlayerId,
    ) -> logic::Condition {
    }

    #[must_use]
    pub(crate) fn bind_then_source(
        &self,
        then: &logic::Effect,
        source: Entity,
        chosen: Option<Entity>,
    ) -> logic::Effect {
    }

    #[must_use]
    pub(crate) fn bind_then_condition(
        &self,
        condition: &logic::Condition,
        source: Entity,
        chosen: Option<Entity>,
    ) -> logic::Condition {
    }

    #[must_use]
    pub(crate) fn referenced_objects<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        reference: &terms::ArgRef,
    ) -> Vec<Entity> {
    }

    #[must_use]
    pub(crate) fn named_subject<E: Event>(
        &self,
        effect: &logic::Effect,
        context: &rules::EffectContext<'_, E>,
    ) -> rules::NamedSubject {
    }

    #[must_use]
    pub(crate) fn spell_of<E: Event>(&self, context: &rules::EffectContext<'_, E>) -> Entity {}

    #[must_use]
    pub(crate) fn cast_objects<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        reference: &terms::ArgRef,
        cause: rules::EventId,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn exile_objects<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        reference: &terms::ArgRef,
        cause: rules::EventId,
        then: Option<&logic::Effect>,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn reveal_objects<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        reference: &terms::ArgRef,
        cause: rules::EventId,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn search_outputs<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        affected: &[players::PlayerId],
        kind: &terms::EffectKind,
        cause: rules::EventId,
        amount: impl Fn(terms::Amount) -> u32,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_game_effects<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        affected: &[players::PlayerId],
        cause: rules::EventId,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_destruction_effects<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        permanent_target: Option<Entity>,
        named_subject: rules::NamedSubject,
        names_unresolved_top_card: bool,
        cause: rules::EventId,
        then: Option<&logic::Effect>,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_damage_effect<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        object: Option<Entity>,
        cause: rules::EventId,
        amount: impl Fn(terms::Amount) -> u32,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn copied_definition<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        source: &terms::ArgRef,
        colors: Option<&Vec<terms::Color>>,
        additional_subtypes: &[terms::SubtypeId],
        power_toughness: Option<&terms::PowerToughness>,
        no_mana_cost: bool,
        keyword_grants: &[logic::Keyword],
    ) -> Option<logic::CardDefinition> {
    }

    #[must_use]
    pub(crate) fn move_to_zone<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        permanent_target: Option<Entity>,
        zone: &terms::Zone,
        counters: &[terms::CounterAmount],
        from: Option<&terms::ZoneName>,
        tapped: bool,
        enters_face: Option<terms::Face>,
        cause: rules::EventId,
        then: Option<&logic::Effect>,
    ) -> Option<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn put_into_zone_output<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        permanent_target: Option<bevy::prelude::Entity>,
        kind: &terms::EffectKind,
        cause: rules::EventId,
        then: Option<&logic::Effect>,
    ) -> Option<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn single_object_output<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        permanent_target: Option<Entity>,
        cause: rules::EventId,
    ) -> Option<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn copy_spell_outputs<E: Event>(
        &self,
        count: &terms::Amount,
        player: players::PlayerId,
        except: Option<terms::KeywordId>,
        context: &rules::EffectContext<'_, E>,
        cause: rules::EventId,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_special_effects<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        affected: &[players::PlayerId],
        permanent_target: Option<Entity>,
        cause: rules::EventId,
        then: Option<&logic::Effect>,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn resolve_amount<E: Event>(
        &self,
        amount: &terms::Amount,
        context: &rules::EffectContext<'_, E>,
    ) -> u32 {
    }

    #[must_use]
    pub(crate) fn player_quantity_amount<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        found: terms::PlayerQuantityOf,
    ) -> u32 {
    }

    #[must_use]
    pub(crate) fn counters_amount<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        kind: terms::CounterId,
        of: terms::ArgRef,
    ) -> u32 {
    }

    #[must_use]
    pub(crate) fn tapped_creature_power<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
    ) -> u32 {
    }

    #[must_use]
    pub(crate) fn happened_count_amount<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        pattern: &rules::EventPattern,
        window: rules::Window,
        before: Option<terms::ArgRef>,
    ) -> u32 {
    }

    #[must_use]
    pub(crate) fn paid_additional_count<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        id: terms::KeywordId,
        instance: u32,
        of: terms::ArgRef,
    ) -> u32 {
    }

    #[must_use]
    pub(crate) fn entering_choice_amount<E: Event>(
        &self,
        context: &rules::EffectContext<'_, E>,
        id: terms::KeywordId,
        instance: u32,
        of: terms::ArgRef,
    ) -> u32 {
    }

    #[must_use]
    pub(crate) fn perform_status_effects<E: Event>(
        &self,
        kind: &terms::EffectKind,
        context: &rules::EffectContext<'_, E>,
        permanent_target: Option<Entity>,
        cause: rules::EventId,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn perform_continuous_effects(
        &self,
        kind: &terms::EffectKind,
        effect: &logic::Effect,
        permanent_target: Option<Entity>,
        affected: &[players::PlayerId],
        cause: rules::EventId,
        amount: impl Fn(terms::Amount) -> u32,
        controller: terms::PlayerId,
        source: Entity,
    ) -> Vec<rules::EffectOutput> {
    }

    #[must_use]
    pub(crate) fn lasting_targets_for_created_objects<E: Event>(
        &self,
        kind: &terms::EffectKind,
        effect: &logic::Effect,
        context: &rules::EffectContext<'_, E>,
        permanent_target: Option<Entity>,
    ) -> Vec<Option<Entity>> {
    }

    #[must_use]
    pub(crate) fn can_pay<E: Event>(
        &self,
        scaled: &terms::ScaledCost,
        payer: players::PlayerId,
        context: &rules::EffectContext<'_, E>,
    ) -> bool {
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use magic_vocabulary::terms::arg_ref::HOOKED_PLAYER;

    use super::EffectPerformer;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs =
                    EffectPerformer.perform(&effects::draw(1).affected_by(HOOKED_PLAYER), &context);
                assert_eq!(outputs.len(), 1);
                assert!(EffectPerformer.can_perform(
                    &effects::draw(1).affected_by(HOOKED_PLAYER),
                    p1.id,
                    &context
                ));
                assert!(EffectPerformer::amount_reads_total(
                    &magic_vocabulary::terms::Amount::LifeLostByPreviousEffect
                ));
                assert!(!EffectPerformer::amount_reads_total(
                    &magic_vocabulary::terms::Amount::Fixed(2)
                ));
                assert!(EffectPerformer.kind_reads_total(
                    &magic_vocabulary::terms::EffectKind::GainLife(
                        magic_vocabulary::terms::Amount::LifeLostByPreviousEffect,
                    )
                ));
                assert!(!EffectPerformer.kind_reads_total(
                    &magic_vocabulary::terms::EffectKind::GainLife(
                        magic_vocabulary::terms::Amount::Fixed(2),
                    )
                ));
            })
            .unwrap();
    }
}
