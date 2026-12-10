use crate::events;
use crate::{BATTLEFIELD, STACK};
use bevy::ecs::message::Messages;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::{ScheduleSystem, SystemState};
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, ResMut, World};

use crate::MAY;
use crate::RESOLUTION_CAUSE;
use crate::actions;
use crate::effects;
use crate::players;
use crate::rules;
use crate::stack;
use crate::zones;
use vocabulary::logic;
use vocabulary::logic::event::Event;
use vocabulary::terms;

/// 608.2. If the object that’s resolving is an instant spell, a sorcery spell, or an ability, its
/// resolution may involve several steps. The steps described in rules 608.2a and 608.2b are
/// followed first. The steps described in rules 608.2c–m are then followed as appropriate, in no
/// specific order. The steps described in rule 608.2n and 608.2p are followed last.
///
/// 608.2c The controller of the spell or ability follows its instructions in the order written.
/// However, replacement effects may modify these actions. In some cases, later text on the card may
/// modify the meaning of earlier text (for example, “Destroy target creature. It can’t be
/// regenerated” or “Counter target spell. If that spell is countered this way, put it on top of its
/// owner’s library instead of into its owner’s graveyard.”) Don’t just apply effects step by step
/// without thinking in these cases—read the whole text and apply the rules of English to the text.
///
/// # Notes
///
/// `resolve_effects` runs one instruction, applies its deferred writes, then settles the move and
/// state-based passes before it computes the next instruction's effect: the later instruction never
/// runs before the earlier one's events happened. This is 608.2c's "in the order written", with
/// 400.6's one move event and 603.2's detection inside the settle pass.
///
/// 608.2d: "The player can’t choose an option that’s illegal or impossible" is checked only for a
/// `MayOrElse` effect: its yes branch is dry-run through `EffectPerformer::can_perform`, and an
/// impossible yes takes the otherwise branch without a prompt. A plain `may` is still offered even
/// when its effect cannot happen: a dry run of a choice-driven effect (sacrifice picks, targets)
/// may report "nothing" before the choice is made.
///
/// # See also
///
/// 608.2h If an effect requires information from the game (such as the number of creatures on the
/// battlefield), the answer is determined only once, when the effect is applied. If the effect
/// requires information from a specific object, including the source of the ability itself, the
/// effect uses the current information of that object if it’s in the public zone it was expected to
/// be in; if it’s no longer in that zone, or if the effect has moved it from a public zone to a
/// hidden zone, the effect uses the object’s last known information. See rule 113.7a. If an ability
/// states that an object does something, it’s the object as it exists—or as it most recently
/// existed—that does it, not the ability.
///
/// 608.2d If an effect of a spell or ability offers any choices other than choices already made as
/// part of casting the spell, activating the ability, or otherwise putting the spell or ability on
/// the stack, the player announces these while applying the effect. The player can’t choose an
/// option that’s illegal or impossible, with the exception that having a library with no cards in
/// it doesn’t make drawing a card an impossible action (see rule 121.3). If an effect divides or
/// distributes something, such as damage or counters, as a player chooses among any number of
/// untargeted players and/or objects, the player chooses the amount and division such that each
/// chosen player or object receives at least one of whatever is being divided. (Note that if an
/// effect divides or distributes something, such as damage or counters, as a player chooses among
/// some number of target objects and/or players, the amount and division were determined as the
/// spell or ability was put onto the stack rather than at this time; see rule 601.2d.)
pub fn r608_2_r608_2c_resolve() -> ScheduleConfigs<ScheduleSystem> {
    (take_the_may_answer, ask_for_may, resolve_effects).chain()
}

fn ask_for_may(
    mut resolutions: MessageReader<stack::Resolution>,
    mut asks: MessageWriter<actions::Ask>,
    may: ResMut<stack::ResolutionMayState>,
    lookups: stack::ResolutionLookups<'_, '_>,
    answers: rules::Rules,
) {
    let may = may.into_inner();
    for resolution in resolutions.read() {
        let spell = **resolution;
        if may.pending == Some(spell) || may.decision.is_some() {
            continue;
        }
        if !lookups.in_zone.get(spell).is_ok_and(|zone| answers.zones.contains(STACK, **zone)) {
            continue;
        }
        let Some(effect) = effect_of(&lookups, spell) else {
            continue;
        };
        let Ok(controller) = lookups.controllers.get(spell) else {
            continue;
        };
        let yes = the_branch_for_yes(effect.clone());
        let Some(chooser) = may_chooser(&answers, spell, effect.may, **controller) else {
            continue;
        };
        let chosen_target = lookups.chosen_targets.get(spell).ok().map(|chosen| **chosen);
        let player_targets = player_targets_for(&lookups, chosen_target, &yes, **controller);
        let context_event = events::AbilityContext {
            spell_or_ability: spell,
        };
        let context = effect_context(
            &lookups,
            &answers,
            &context_event,
            spell,
            &yes,
            **controller,
            chosen_target,
            &player_targets,
            Vec::new(),
            true,
        );
        let can_perform_yes = rules::EffectPerformer.can_perform(&yes, &context);
        bevy::log::debug!(
            target: "verdigris::608.2d",
            ?spell,
            ?yes,
            source = ?context.source,
            chosen_target = ?context.chosen_target,
            battlefield_target = ?context.battlefield_target,
            can_perform_yes,
            "may choice at resolution"
        );
        if !can_perform_yes {
            may.decision = Some(false);
            continue;
        }
        asks.write(actions::Ask(actions::Choice::Pick(
            actions::PickChoice::from_may(chooser, spell, Some(spell)),
        )));
        may.pending = Some(spell);
        may.chooser = Some(chooser);
    }
}

fn take_the_may_answer(
    mut answered: MessageReader<actions::Answered>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
) {
    for answer in answered.read() {
        let actions::Choice::Pick(choice) = &answer.choice else {
            continue;
        };
        if choice.id != MAY || may.chooser != Some(choice.player) {
            continue;
        }
        let actions::Action::Choose(picked) = &answer.answer else {
            continue;
        };
        let Some(ability) = may.pending.take() else {
            continue;
        };
        may.chooser = None;
        may.decision = Some(!picked.is_empty());
        resolutions.write(stack::Resolution(ability));
    }
}

fn resolve_effects(world: &mut World) {
    let (spells, cursor) = {
        let messages = world.resource::<Messages<stack::Resolution>>();
        let may = world.resource::<stack::ResolutionMayState>();
        let mut cursor = may.resolutions_read.clone();
        let spells: Vec<Entity> = cursor.read(messages).map(|resolution| **resolution).collect();
        (spells, cursor)
    };
    world.resource_mut::<stack::ResolutionMayState>().resolutions_read = cursor;
    for spell in spells {
        let mut next: Option<logic::Effect> = None;
        let mut created: Vec<Entity> = Vec::new();
        loop {
            let Some((follow_up, objects)) =
                resolve_instruction(world, spell, next.take(), &created)
            else {
                break;
            };
            created = objects;
            next = Some(follow_up);
            bevy::log::trace!(target: "verdigris::608.2c", ?spell, "settle between instructions");
            rules::bevy_systems::settle_events::settle_events(world);
        }
    }
}

fn resolve_instruction(
    world: &mut World,
    spell: Entity,
    next: Option<logic::Effect>,
    created: &[Entity],
) -> Option<(logic::Effect, Vec<Entity>)> {
    let mut state = SystemState::<(
        ResMut<stack::ResolutionMayState>,
        stack::ResolutionLookups,
        rules::Rules,
        Commands,
    )>::new(world);
    let Ok((mut may, lookups, answers, mut commands)) = state.get_mut(world) else {
        state.apply(world);
        return None;
    };
    if !lookups.in_zone.get(spell).is_ok_and(|zone| answers.zones.contains(STACK, **zone)) {
        state.apply(world);
        return None;
    }
    let is_first = next.is_none();
    if is_first && may.pending == Some(spell) {
        state.apply(world);
        return None;
    }
    let decision = if is_first { may.decision.take() } else { None };
    let Some(effect) = next.or_else(|| effect_of(&lookups, spell)) else {
        state.apply(world);
        return None;
    };
    let effect = match decision {
        Some(true) => the_branch_for_yes(effect),
        Some(false) => {
            let Some(branch) = the_branch_for_no(effect) else {
                state.apply(world);
                return None;
            };
            branch
        }
        None => effect,
    };
    let Ok(controller) = lookups.controllers.get(spell) else {
        state.apply(world);
        return None;
    };
    let controller = **controller;
    let chosen_target = lookups
        .chosen_targets
        .get(spell)
        .ok()
        .map(|chosen| **chosen)
        .or_else(|| (!is_first).then(|| created.first().copied()).flatten());
    let player_targets = player_targets_for(&lookups, chosen_target, &effect, controller);
    let context_event = events::AbilityContext {
        spell_or_ability: spell,
    };
    let context = effect_context(
        &lookups,
        &answers,
        &context_event,
        spell,
        &effect,
        controller,
        chosen_target,
        &player_targets,
        created.to_vec(),
        is_first,
    );
    let mut then = None;
    let mut objects = Vec::new();
    let mut output_count = 0usize;
    for output in rules::EffectPerformer.perform(&effect, &context) {
        output_count = output_count.saturating_add(1);
        let (produced, next_follow_up) = output.write(&mut commands, &[]);
        if next_follow_up.is_some() {
            then = next_follow_up;
            objects = produced;
        }
    }
    bevy::log::trace!(
        target: "verdigris::608.2c",
        ?spell,
        is_first,
        ?effect,
        chosen_target = ?context.chosen_target,
        battlefield_target = ?context.battlefield_target,
        source = ?context.source,
        output_count,
        created = created.len(),
        has_follow_up = then.is_some(),
        "instruction performed"
    );
    state.apply(world);
    then.map(|follow_up| (follow_up, objects))
}

fn effect_context<'a, E: Event>(
    lookups: &stack::ResolutionLookups<'_, '_>,
    answers: &'a rules::Rules<'a, 'a>,
    event: &'a E,
    spell: Entity,
    effect: &logic::Effect,
    controller: players::PlayerId,
    chosen_target: Option<Entity>,
    players: &'a [players::PlayerId],
    created: Vec<Entity>,
    is_first: bool,
) -> rules::EffectContext<'a, E> {
    let target_zone = chosen_target.and_then(|target| lookups.in_zone.get(target).ok());
    let battlefield_target = battlefield_target_for(
        lookups,
        chosen_target,
        target_zone,
        spell,
        effect,
        &answers.zones,
        answers,
    );
    let source = lookups.abilities.get(spell).map_or(spell, |ability| ability.source);
    let initial_created = lookups
        .abilities
        .get(spell)
        .ok()
        .and_then(|ability| ability.event_args.arg(vocabulary::card_text::effects::RESULT_OBJECTS))
        .and_then(|value| match value {
            vocabulary::logic::ArgValue::Entities(entities) => Some(entities),
            _ => None,
        })
        .unwrap_or_default();
    rules::EffectContext {
        source,
        controller,
        chosen_target,
        battlefield_target,
        created: if is_first { initial_created } else { created },
        players,
        event,
        hooked: None,
        answers,
        applied: &[],
        cause: RESOLUTION_CAUSE,
    }
}

fn may_chooser(
    answers: &rules::Rules,
    spell: Entity,
    subject: Option<rules::Subject>,
    controller: players::PlayerId,
) -> Option<players::PlayerId> {
    let rules::Subject::One(reference) = subject? else {
        return Some(controller);
    };
    let context = events::AbilityContext {
        spell_or_ability: spell,
    };
    match answers.resolve(reference, &context) {
        Some(rules::ArgValue::Player(player)) => Some(player),
        _ => Some(controller),
    }
}

fn battlefield_target_for(
    lookups: &stack::ResolutionLookups<'_, '_>,
    chosen_target: Option<Entity>,
    target_zone: Option<&zones::InZone>,
    spell: Entity,
    effect: &effects::Effect,
    zones: &zones::ZoneLookup,
    answers: &rules::Rules,
) -> Option<Entity> {
    chosen_target
        .filter(|_| target_zone.is_some_and(|zone| zones.contains(BATTLEFIELD, **zone)))
        .or_else(|| self_target_on_battlefield(lookups, spell, effect, zones, answers))
}

fn self_target_on_battlefield(
    lookups: &stack::ResolutionLookups<'_, '_>,
    spell: Entity,
    effect: &effects::Effect,
    zones: &zones::ZoneLookup,
    answers: &rules::Rules,
) -> Option<Entity> {
    let ability = lookups.abilities.get(spell).ok()?;
    let target = effect.target.as_ref()?;
    let context = events::AbilityContext {
        spell_or_ability: spell,
    };
    let mut candidates = vec![ability.source];
    for (_, value) in &ability.event_args.args {
        if let Some(entity) = value.entity() {
            candidates.push(entity);
        }
        if let Some(entities) = value.entities() {
            candidates.extend(entities);
        }
    }
    candidates.into_iter().find(|candidate| {
        answers.eval(&target.filter, &context, Some(*candidate))
            && lookups.in_zone.get(*candidate).is_ok_and(|zone| zones.contains(BATTLEFIELD, **zone))
    })
}

fn effect_of(lookups: &stack::ResolutionLookups<'_, '_>, spell: Entity) -> Option<effects::Effect> {
    lookups
        .definitions
        .get(spell)
        .ok()
        .and_then(|definition| definition.spell_ability().cloned())
        .or_else(|| lookups.abilities.get(spell).ok().map(|ability| ability.effect.clone()))
}

fn the_branch_for_yes(effect: logic::Effect) -> logic::Effect {
    match effect.kind {
        terms::EffectKind::MayOrElse { then, .. } => *then,
        kind => logic::Effect { kind, ..effect },
    }
}

fn the_branch_for_no(effect: logic::Effect) -> Option<logic::Effect> {
    match effect.kind {
        terms::EffectKind::MayOrElse { otherwise, .. } => Some(*otherwise),
        _ => None,
    }
}

fn player_targets_for(
    lookups: &stack::ResolutionLookups<'_, '_>,
    chosen_target: Option<Entity>,
    effect: &effects::Effect,
    controller: players::PlayerId,
) -> Vec<players::PlayerId> {
    chosen_target.filter(|target| lookups.lives.get(*target).is_ok()).map_or_else(
        || resolve_player_targets(lookups, effect, controller),
        |target| vec![players::PlayerId(target)],
    )
}

fn resolve_player_targets(
    lookups: &stack::ResolutionLookups<'_, '_>,
    effect: &effects::Effect,
    controller: players::PlayerId,
) -> Vec<players::PlayerId> {
    let in_game: Vec<players::PlayerId> =
        lookups.lives.iter().map(|(player, _)| players::PlayerId(player)).collect();
    match effect.affected {
        Some(rules::Subject::Each(set)) => set.resolve(Some(controller), &in_game),
        Some(rules::Subject::One(reference)) if reference == rules::YOU => vec![controller],
        Some(rules::Subject::One(_) | rules::Subject::An(_)) | None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use crate::mana;
    use crate::pt;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn each_opponent_draws_at_the_beginning_of_master_of_the_feasts_upkeep() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(1, turns::Step::Untap)
            .players([P1.battlefield([MASTER_OF_THE_FEAST]), P2]);
        let p1_hand_before = game.player(p1).cards_in(HAND).count();
        let p2_hand_before = game.player(p2).cards_in(HAND).count();

        game.play([p1.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(game.player(p1).cards_in(HAND).count(), p1_hand_before);
        assert_eq!(game.player(p2).cards_in(HAND).count(), p2_hand_before + 1);
        Ok(())
    }

    #[test]
    fn in_a_three_player_game_both_opponents_draw_at_masters_upkeep() -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::builder().turn(1, turns::Step::Untap).players([
            P1.battlefield([MASTER_OF_THE_FEAST]),
            P2,
            P3,
        ]);
        let p1_hand_before = game.player(p1).cards_in(HAND).count();
        let p2_hand_before = game.player(p2).cards_in(HAND).count();
        let p3_hand_before = game.player(p3).cards_in(HAND).count();

        game.play([
            p1.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;

        assert_eq!(game.player(p1).cards_in(HAND).count(), p1_hand_before);
        assert_eq!(game.player(p2).cards_in(HAND).count(), p2_hand_before + 1);
        assert_eq!(game.player(p3).cards_in(HAND).count(), p3_hand_before + 1);
        Ok(())
    }

    #[test]
    fn bolt_deals_damage_to_a_player() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(p2).end_turn(), p2.end_turn()])?;
        assert_eq!(game.life(p2), 17);
        Ok(())
    }

    #[test]
    fn bolt_kills_bears() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, TRAGIC_SLIP]).mana_pool(mana![R, B]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [bears_1, bears_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [tragic] = game.player(p1).cards_in(HAND).exactly::<1>(TRAGIC_SLIP)?;
        game.play([
            p1.cast(bolt).targeting(bears_1).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(tragic).targeting(bears_2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        assert!(game.moved(bears_1).to(GRAVEYARD).of(p2));
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        assert!(game.moved(tragic).to(GRAVEYARD).of(p1));
        assert!(game.moved(bears_2).to(GRAVEYARD).of(p2));
        assert_eq!(game.pt(bears_2), Some(pt!(-11, -11)));
        Ok(())
    }

    #[test]
    fn murder_kills_bears() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MURDER]).mana_pool(mana![1, B, B]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([p1.cast(murder).targeting(bears).end_turn(), p2.end_turn()])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn instant_spells_move_creatures_to_their_owners_corresponding_zones() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE, UNSUMMON])
                .mana_pool(mana![1, B, U])
                .battlefield_owned_by(&P2, [GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [controlled_bears] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [owned_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [doom_blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;
        game.play([
            p1.cast(doom_blade).targeting(controlled_bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(unsummon).targeting(owned_bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(controlled_bears).to(GRAVEYARD).of(p2));
        assert!(game.moved(doom_blade).to(GRAVEYARD).of(p1));
        assert!(game.moved(owned_bears).to(HAND).of(p2));
        assert!(game.player(p2).cards_in(HAND).has(GRIZZLY_BEARS));
        Ok(())
    }
}
