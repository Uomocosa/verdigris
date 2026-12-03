use crate::events;
use crate::{BATTLEFIELD, STACK};
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, ParamSet, ResMut};

use crate::Attempt;
use crate::MAY;
use crate::RESOLUTION_CAUSE;
use crate::actions;
use crate::cards;
use crate::counters;
use crate::damage;
use crate::effects;
use crate::players;
use crate::rules;
use crate::stack;
use crate::turns;
use crate::zones;
use vocabulary::logic;

type EffectMessageWriters<'a, 'b, 'c, 'd, 'e, 'f, 'g, 'h> = (
    MessageWriter<'a, effects::PowerToughnessModified>,
    MessageWriter<'b, effects::KeywordGranted>,
    MessageWriter<'c, effects::ColorChanged>,
    MessageWriter<'d, Attempt<events::Mill>>,
    MessageWriter<'e, Attempt<events::Create>>,
    MessageWriter<'f, effects::LifeTotalSet>,
    MessageWriter<'g, Attempt<events::Regenerate>>,
    MessageWriter<'h, Attempt<events::AddTurn>>,
);

type DirectEffectWriters<'a, 'b, 'c, 'd> = (
    MessageWriter<'a, Attempt<events::DealDamage>>,
    MessageWriter<'b, Attempt<events::Destroy>>,
    MessageWriter<'c, Attempt<events::Counter>>,
    MessageWriter<'d, Attempt<events::Exile>>,
);

type PlayerEffectWriters<'a, 'b, 'c, 'd, 'e, 'f, 'g, 'h> = (
    MessageWriter<'a, Attempt<events::LoseLife>>,
    MessageWriter<'b, actions::DiscardRequest>,
    MessageWriter<'c, Attempt<events::GainLife>>,
    MessageWriter<'d, Attempt<events::Draw>>,
    MessageWriter<'e, Attempt<events::WinGame>>,
    MessageWriter<'f, Attempt<events::AddPhase>>,
    MessageWriter<'g, Attempt<events::PutCounters>>,
    MessageWriter<'h, events::sacrifice::SacrificeRequest>,
);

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
        let Some(chooser) = may_chooser(&answers, spell, effect.may, **controller) else {
            continue;
        };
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

fn resolve_effects(
    mut resolutions: MessageReader<stack::Resolution>,
    mut direct: ParamSet<DirectEffectWriters<'_, '_, '_, '_>>,
    mut commands: Commands,
    mut may: ResMut<stack::ResolutionMayState>,
    mut player_effects: ParamSet<PlayerEffectWriters<'_, '_, '_, '_, '_, '_, '_, '_>>,
    mut effect_messages: ParamSet<EffectMessageWriters<'_, '_, '_, '_, '_, '_, '_, '_>>,
    lookups: stack::ResolutionLookups<'_, '_>,
    answers: rules::Rules,
) {
    for resolution in resolutions.read() {
        let spell = **resolution;
        if !lookups.in_zone.get(spell).is_ok_and(|zone| answers.zones.contains(STACK, **zone)) {
            continue;
        }
        let Some(effect) = effect_of(&lookups, spell) else {
            continue;
        };
        let Ok(controller) = lookups.controllers.get(spell) else {
            continue;
        };
        let controller = **controller;
        if may.pending == Some(spell) || may.decision.take() == Some(false) {
            continue;
        }
        let chosen_target = lookups.chosen_targets.get(spell).ok().map(|chosen| **chosen);
        let player_targets = player_targets_for(&lookups, chosen_target, &effect, controller);
        let target_zone = chosen_target.and_then(|target| lookups.in_zone.get(target).ok());
        let battlefield_target = battlefield_target_for(
            &lookups,
            chosen_target,
            target_zone,
            spell,
            &effect,
            &answers.zones,
            &answers,
        );
        for kind in std::iter::once(effect.kind).chain(effect.follow_ups.into_iter().flatten()) {
            let kind = resolve_conditional(&answers, spell, battlefield_target, kind);
            match kind {
                effects::EffectKind::Damage(amount) => {
                    request_damage(&mut direct.p0(), &lookups, spell, chosen_target, amount);
                }
                #[rustfmt::skip] effects::EffectKind::Destroy => request_destroy(&mut direct.p1(), battlefield_target),
                #[rustfmt::skip]
                effects::EffectKind::Regenerate => request_regenerate(&mut effect_messages.p6(), battlefield_target),
                #[rustfmt::skip]
                effects::EffectKind::Exile => request_exile(&mut direct.p3(), &lookups, spell, chosen_target),
                effects::EffectKind::Counter => {
                    request_counter(&mut direct.p2(), chosen_target, target_zone, &answers.zones);
                }
                effects::EffectKind::CreateTokens { count, definition } => {
                    request_tokens(
                        &mut commands,
                        &mut effect_messages.p4(),
                        controller,
                        count,
                        definition,
                    );
                }
                effects::EffectKind::Draw(count) => {
                    request_draws(&mut player_effects.p3(), &player_targets, controller, count);
                }
                effects::EffectKind::Mill(count) => {
                    request_mills(
                        &mut effect_messages.p3(),
                        &player_targets,
                        controller,
                        count,
                    );
                }
                effects::EffectKind::LoseLife(amount) => {
                    request_life_loss(&mut player_effects.p0(), &player_targets, amount);
                }
                #[rustfmt::skip]
                effects::EffectKind::Poison(amount) => request_counters(&mut player_effects.p6(), &player_targets, battlefield_target, amount),
                effects::EffectKind::GainLife(amount) => {
                    request_life_gain(
                        &mut player_effects.p2(),
                        &player_targets,
                        controller,
                        amount,
                    );
                }
                effects::EffectKind::SetLifeTotal(total) => {
                    request_life_totals(&mut effect_messages.p5(), &player_targets, total);
                }
                effects::EffectKind::Discard(count) => {
                    request_discard(&mut player_effects.p1(), &player_targets, count);
                }
                #[rustfmt::skip] effects::EffectKind::Sacrifice(count) => request_sacrifice(&mut player_effects.p7(), &player_targets, count),
                effects::EffectKind::ModifyPowerToughness { power, toughness } => {
                    request_modify_power_toughness(
                        &mut effect_messages,
                        battlefield_target,
                        power,
                        toughness,
                        effect.duration,
                    );
                }
                #[rustfmt::skip] effects::EffectKind::GainKeyword(keyword) => request_gain_keyword(&mut effect_messages, battlefield_target, keyword),
                #[rustfmt::skip] effects::EffectKind::BecomeColor(colors) => request_color_change(&mut effect_messages, battlefield_target, colors),
                #[rustfmt::skip] effects::EffectKind::WinTheGame => { player_effects.p4().write(Attempt(events::WinGame { player: controller })); }
                #[rustfmt::skip] effects::EffectKind::AdditionalPhase(phase) => request_additional_phase(&mut player_effects.p5(), controller, phase),
                #[rustfmt::skip] effects::EffectKind::ExtraTurn => request_extra_turns(&mut effect_messages.p7(), &player_targets, controller),
                #[rustfmt::skip] effects::EffectKind::DestroyAll(filter) => request_destroy_all(&mut direct.p1(), spell, &filter, &answers),
                #[rustfmt::skip] effects::EffectKind::DoublePower | effects::EffectKind::Conditional { .. } => {}
            }
        }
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
    [Some(ability.source), ability.object].into_iter().flatten().find(|candidate| {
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

fn resolve_conditional(
    answers: &rules::Rules,
    spell: Entity,
    battlefield_target: Option<Entity>,
    kind: effects::EffectKind,
) -> effects::EffectKind {
    let effects::EffectKind::Conditional {
        when,
        then,
        otherwise,
    } = kind
    else {
        return kind;
    };
    let context = events::AbilityContext {
        spell_or_ability: spell,
    };
    if answers.eval(&when, &context, battlefield_target) {
        *then
    } else {
        *otherwise
    }
}

fn request_destroy(
    destructions: &mut MessageWriter<Attempt<events::Destroy>>,
    target: Option<Entity>,
) {
    if let Some(target) = target {
        destructions.write(Attempt(events::Destroy {
            permanent: target,
            cause: RESOLUTION_CAUSE,
        }));
    }
}

fn request_destroy_all(
    destructions: &mut MessageWriter<Attempt<events::Destroy>>,
    spell: Entity,
    filter: &effects::Filter,
    answers: &rules::Rules,
) {
    let context = events::AbilityContext {
        spell_or_ability: spell,
    };
    let all: Vec<Entity> = answers
        .entities
        .iter()
        .filter(|entity| {
            answers
                .in_zone
                .get(entity.id())
                .is_ok_and(|zone| answers.zones.contains(BATTLEFIELD, **zone))
                && answers.eval(filter, &context, Some(entity.id()))
        })
        .map(|entity| entity.id())
        .collect();
    for permanent in all {
        destructions.write(Attempt(events::Destroy {
            permanent,
            cause: RESOLUTION_CAUSE,
        }));
    }
}

fn request_regenerate(
    regenerates: &mut MessageWriter<Attempt<events::Regenerate>>,
    target: Option<Entity>,
) {
    if let Some(target) = target {
        regenerates.write(Attempt(events::Regenerate {
            permanent: target,
            cause: RESOLUTION_CAUSE,
        }));
    }
}

fn request_counter(
    countered: &mut MessageWriter<Attempt<events::Counter>>,
    target: Option<Entity>,
    target_zone: Option<&zones::InZone>,
    zones: &zones::ZoneLookup,
) {
    let target_on_stack = target_zone.is_some_and(|zone| zones.contains(STACK, **zone));
    if let Some(target) = target
        && target_on_stack
    {
        countered.write(Attempt(events::Counter {
            spell: target,
            cause: RESOLUTION_CAUSE,
        }));
    }
}

fn request_exile(
    exiles: &mut MessageWriter<Attempt<events::Exile>>,
    lookups: &stack::ResolutionLookups<'_, '_>,
    spell: Entity,
    chosen_target: Option<Entity>,
) {
    let source =
        chosen_target.or_else(|| lookups.abilities.get(spell).ok().map(|ability| ability.source));
    if let Some(target) = source {
        exiles.write(Attempt(events::Exile {
            object: target,
            cause: RESOLUTION_CAUSE,
        }));
    }
}

fn request_modify_power_toughness(
    effect_messages: &mut ParamSet<EffectMessageWriters<'_, '_, '_, '_, '_, '_, '_, '_>>,
    target: Option<Entity>,
    power: i32,
    toughness: i32,
    duration: effects::Duration,
) {
    if let Some(target) = target {
        effect_messages.p0().write(effects::PowerToughnessModified {
            target,
            power,
            toughness,
            duration,
        });
    }
}

fn request_gain_keyword(
    effect_messages: &mut ParamSet<EffectMessageWriters<'_, '_, '_, '_, '_, '_, '_, '_>>,
    target: Option<Entity>,
    keyword: logic::Keyword,
) {
    if let Some(target) = target {
        effect_messages.p1().write(effects::KeywordGranted { target, keyword });
    }
}

fn request_color_change(
    effect_messages: &mut ParamSet<EffectMessageWriters<'_, '_, '_, '_, '_, '_, '_, '_>>,
    target: Option<Entity>,
    colors: Vec<cards::Color>,
) {
    if let Some(target) = target {
        effect_messages.p2().write(effects::ColorChanged { target, colors });
    }
}

fn request_counters(
    put_counters: &mut MessageWriter<Attempt<events::PutCounters>>,
    players: &[players::PlayerId],
    battlefield_target: Option<Entity>,
    amount: counters::CounterAmount,
) {
    for player in players {
        put_counters.write(Attempt(events::PutCounters {
            recipient: **player,
            kind: amount.kind,
            amount: amount.count,
        }));
    }
    if let Some(recipient) = battlefield_target {
        put_counters.write(Attempt(events::PutCounters {
            recipient,
            kind: amount.kind,
            amount: amount.count,
        }));
    }
}

fn request_damage(
    damage_dealt: &mut MessageWriter<Attempt<events::DealDamage>>,
    lookups: &stack::ResolutionLookups<'_, '_>,
    spell: Entity,
    target: Option<Entity>,
    amount: u32,
) {
    let Some(target) = target else {
        return;
    };
    if lookups.lives.get(target).is_err()
        && lookups.definitions.get(target).is_err()
        && lookups.abilities.get(target).is_err()
    {
        return;
    }
    let source = lookups.abilities.get(spell).map_or(spell, |ability| ability.source);
    damage_dealt.write(Attempt(events::DealDamage {
        source,
        recipient: target,
        amount,
        cause: RESOLUTION_CAUSE,
    }));
}

fn request_draws(
    draws: &mut MessageWriter<Attempt<events::Draw>>,
    players: &[players::PlayerId],
    fallback: players::PlayerId,
    count: u32,
) {
    for player in players_or_fallback(players, fallback) {
        draws.write(Attempt(events::Draw {
            player,
            amount: count,
            cause: RESOLUTION_CAUSE,
        }));
    }
}

fn request_life_loss(
    life_lost: &mut MessageWriter<Attempt<events::LoseLife>>,
    players: &[players::PlayerId],
    amount: u32,
) {
    for player in players {
        life_lost.write(Attempt(events::LoseLife {
            player: *player,
            amount,
        }));
    }
}

fn request_life_totals(
    settings: &mut MessageWriter<effects::LifeTotalSet>,
    players: &[players::PlayerId],
    total: u32,
) {
    for player in players {
        settings.write(effects::LifeTotalSet {
            player: *player,
            total,
        });
    }
}

fn request_discard(
    discarded: &mut MessageWriter<actions::DiscardRequest>,
    players: &[players::PlayerId],
    count: u32,
) {
    for player in players {
        discarded.write(actions::DiscardRequest {
            player: *player,
            count,
            cause: RESOLUTION_CAUSE,
        });
    }
}

fn request_sacrifice(
    sacrifices: &mut MessageWriter<events::sacrifice::SacrificeRequest>,
    players: &[players::PlayerId],
    count: u32,
) {
    for player in players {
        sacrifices.write(events::sacrifice::SacrificeRequest {
            player: *player,
            count,
            cause: RESOLUTION_CAUSE,
        });
    }
}

fn request_mills(
    mills: &mut MessageWriter<Attempt<events::Mill>>,
    players: &[players::PlayerId],
    fallback: players::PlayerId,
    count: u32,
) {
    for player in players_or_fallback(players, fallback) {
        mills.write(Attempt(events::Mill {
            player,
            amount: count,
            cause: RESOLUTION_CAUSE,
        }));
    }
}

fn request_life_gain(
    gained: &mut MessageWriter<Attempt<events::GainLife>>,
    players: &[players::PlayerId],
    fallback: players::PlayerId,
    amount: u32,
) {
    for player in players_or_fallback(players, fallback) {
        gained.write(Attempt(events::GainLife { player, amount }));
    }
}

fn request_additional_phase(
    phases: &mut MessageWriter<Attempt<events::AddPhase>>,
    controller: players::PlayerId,
    phase: turns::Phase,
) {
    phases.write(Attempt(events::AddPhase {
        player: controller,
        phase,
    }));
}

fn request_extra_turns(
    extra_turns: &mut MessageWriter<Attempt<events::AddTurn>>,
    players: &[players::PlayerId],
    fallback: players::PlayerId,
) {
    for player in players_or_fallback(players, fallback) {
        extra_turns.write(Attempt(events::AddTurn {
            player,
            cause: RESOLUTION_CAUSE,
        }));
    }
}

fn request_tokens(
    commands: &mut Commands,
    tokens: &mut MessageWriter<Attempt<events::Create>>,
    controller: players::PlayerId,
    count: u32,
    definition: effects::TokenDefinition,
) {
    for _ in 0..count {
        let token = commands
            .spawn((
                definition.definition(),
                cards::Owner(controller),
                cards::Controller(controller),
                damage::Damage(0),
                cards::Token,
            ))
            .id();
        tokens.write(Attempt(events::Create { token }));
    }
}

fn players_or_fallback(
    players: &[players::PlayerId],
    fallback: players::PlayerId,
) -> Vec<players::PlayerId> {
    if players.is_empty() {
        vec![fallback]
    } else {
        players.to_vec()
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
    fn doom_blade_destroys_a_green_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE]).mana_pool(mana![1, B]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [doom_blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        game.play([
            p1.cast(doom_blade).targeting(bears).end_turn(),
            p2.end_turn(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.moved(doom_blade).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
