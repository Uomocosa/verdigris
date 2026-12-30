use crate::events;
use crate::{BATTLEFIELD, STACK};
use bevy::ecs::message::{MessageMutator, Messages};
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::{ScheduleSystem, SystemState};
use bevy::prelude::{
    Commands, Entity, MessageReader, MessageWriter, ParamSet, Query, Res, ResMut, World,
};

use crate::MAY;
use crate::RESOLUTION_CAUSE;
use crate::actions;
use crate::cards;
use crate::effects;
use crate::players;
use crate::rules;
use crate::rust;
use crate::stack;
use crate::zones;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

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
/// 400.6's one move event and 603.2's detection inside the settle pass. The settle also runs
/// after the final instruction, before 608.2n: a spell's own move (Temporal Mastery's "Exile
/// Temporal Mastery") is performed first, and 608.2n then finds it no longer on the stack.
/// An effect's `then` follow-up that no output carries (token creation returns it, a move or a
/// choose carries it on its event) is run as the next instruction here instead of being dropped.
/// A modal spell's modes are chained the same way: `expand_mode` puts the Modes effect after the
/// current mode's own follow-ups, so every chosen mode runs in printed order, and the Modes
/// effect's own `then` (instructions after every mode) runs when no chosen entry is left.
/// A mode whose instruction moves an object carries the `Modes` effect on the move
/// (`r400_7j_perform_follow_up_on_moved_object` performs a moved object's follow-up, but
/// the performer does nothing for `Modes`): `write_outputs` therefore also returns that
/// follow-up as the next instruction, so `expand_mode` follows the next chosen mode here.
/// Objects produced by several outputs of one instruction (a `for_each` creating in
/// several rounds) accumulate, so the follow-up sees every one of them. A `may` inside
/// a `for_each` round splits the rounds into chained instructions instead
/// (`expand_for_each_may`): one choice per round (608.2d), each round's player bound
/// for `EachPlayer`, the rest after it in both branches of the choice.
///
/// A target requirement after the head instruction takes its slice of the chosen targets
/// in instruction order, like a fused half's: a keyword's contributed spell ability
/// appended after the card's own instructions carries awaken's land target (702.113a).
///
/// 608.2d: "The player can’t choose an option that’s illegal or impossible" is checked only for a
/// `MayOrElse` effect: its yes branch is dry-run through `EffectPerformer::can_perform`, and an
/// impossible yes takes the otherwise branch without a prompt. A plain `may` is still offered even
/// when its effect cannot happen: a dry run of a choice-driven effect (sacrifice picks, targets)
/// may report "nothing" before the choice is made.
///
/// 118.12: a "may pay" is a cost paid as the ability resolves, so `ResolutionPayment` holds it
/// across ticks while 605.3a lets the payer activate mana abilities. 117.2e keeps priority
/// suspended for the whole wait: `answer_asks` resumes only once the ability has finished.
/// 118.12a: "that player pays" names the `may` chooser, not the spell's controller, as the payer.
/// A may-or-else with no instruction before it is asked in the same frame it is reached: there is
/// no earlier instruction to resolve first, and the may-or-else is held for a possible pay cost.
/// A bare may (no otherwise branch) is held the same way when it is reached as a later
/// instruction or as the no branch of an outer may-or-else, and a bare may that pays splits
/// in `split_at_may` so its payment is held too (118.12).
///
/// 608.2c/608.2n: `wait_for_payment` runs before `resolve_effects` in this chain. A successful
/// payment writes the object's `Resolution` in `wait_for_payment`; reading it in the same frame
/// lets 608.2c perform the held yes-branch first. 608.2n (`r608_2n_graveyard`, later in the frame)
/// then removes the object from the stack. Reading that `Resolution` a frame later would let 608.2n
/// finish the object before its last instruction ran.
/// A held untargeted choice (608.2d) resumes the same way: `r608_2d_choose_on_resolution` releases
/// the hold in the actions pipeline, and `resolve_effects` re-writes the object's `Resolution` in
/// the setup pipeline once the held rest has run and nothing else is held, so 608.2n removes the
/// object that frame. Without the re-write the one released `Resolution` is consumed by 608.2n
/// while the hold is still pending and the object stays on the stack and resolves again.
/// `resolve_effects` drains every queued `Resolution` (one entry per object): reading only
/// the next message per frame lets a re-queued message for the previous object lag the
/// cursor behind the next object's, and 608.2n (later in the frame) then removes that next
/// object before its instructions ever run.
/// 608.2n: "As the final part of an ability's resolution, the ability is removed from the stack
/// and ceases to exist."
///
/// A `Choose` nested inside a held may never splits, so no rest was held for it, yet its
/// request is outstanding: `settle_rest` holds a synthesized nothing rest for a spell the
/// same way, or 608.2n would put the spell into the graveyard while the choice is still
/// unanswered, where cipher's exile at 702.99a would find it gone. When the held object
/// has itself left the stack, the whole hold is dropped instead of run, or priority
/// would never resume. The same drop and resume happen when the player who was to answer
/// a held discard or untargeted choice leaves the game (800.4a, so the game goes on).
/// What the engine does then is only this: a held spell still on the stack has its
/// request counted as answered and resumes its rest, and a held spell no longer on
/// the stack loses the whole hold. No other player is asked to make the choice.
/// Difference from 800.4g: “the controller of the object chooses another player to
/// make that choice” (and, if the original choice was to be made by an opponent of
/// the controller, that player chooses another opponent if possible) is not done;
/// the controller is not asked to pick another player. All four pool cards with
/// `choose(..)` let the controller choose, so none reaches that case.
///
/// The same general release in `r800_4a_priority_of_a_player_who_left` covers a held may
/// question and a held library search: if the player who was to answer leaves the game
/// (800.4a; 800.4f for whether to pay a cost, “that cost is not paid”), the may counts as
/// declined and a held payment as not paid, and the rest runs; if the held spell itself
/// left the stack, the whole hold is dropped.
///
/// `settle_rest` drops a follow-up: a `create(..).then(..)` follow-up written before a held
/// `Choose` in the same effect is discarded (`(None, true)` with the follow-up), and a held rest
/// with no request and a follow-up returns the follow-up without the rest. That differs from
/// 608.2c's "follows its instructions in the order written". No pool card writes a create-then
/// follow-up before a `Choose`; recorded, not fixed.
///
/// The re-queue of a held may (`resolve_effects`) runs only for a may that a later instruction
/// held, never for the spell's first instruction's own may. No card reaches the double queue
/// this guards against (a may held by a later instruction after an earlier one made the spell's
/// own target illegal): a `then` may after a target-moving instruction is never offered (below),
/// and `&` makes the may cover the whole spell (a `may` flag on the chain), so no card writes it.
/// No red test is possible, so the one-line guard is recorded here only.
///
/// A held payment's hybrid symbols are asked one at a time (`ManaPool::hybrid_color_question`,
/// shared with casting in `r601_2h_pay`): only when both colours leave the whole cost payable
/// from the pool, and each answer recolours one symbol (107.4e: "Each one represents a cost
/// that can be paid in one of two ways"). `two_hybrid_symbols_are_paid_with_one_of_each_colour`
/// (tests/keywords/extort.rs) shows `{W/B}{W/B}` paid with one white and one black.
///
/// Known bug: the fallback in `write_outputs` runs an effect's `then` also when the performer
/// produced no output at all, e.g. a choose with too few legal objects or a failed move.
/// 400.7j says “If an effect causes an object to move to a public zone, other parts of that
/// effect can find that object”, so a move or choice follow-up must not run when nothing moved
/// or was chosen. No pool card reaches it today: Unearth's return fails only if its card leaves
/// the graveyard in response, and no pool card exiles a graveyard card (activating Unearth
/// twice is refused by its sorcery timing while the first activation is on the stack), and the
/// choose follow-ups in the pool are masked no-ops when nothing is chosen. Fix: gate the
/// fallback on a carrying-type output having been produced, with a red Unearth test once a
/// card can exile a graveyard card in response.
///
/// Tokens created by one instruction enter the battlefield before the next instruction
/// (`enter_created_tokens` writes their move, the settle after it resolves it), so the
/// detectors in that settle see them and a source removed by a later instruction keeps
/// its trigger: Into the Flood Maw gifting a Fish and bouncing a Soul Warden still gains
/// the life (`r601_2h_pay`'s
/// `promising_gift_to_a_warden_that_the_spell_bounces_still_gains_the_life`).
///
/// # See also
///
/// 700.2. A spell or ability is modal if it has two or more options in a bulleted list preceded
/// by instructions for a player to choose a number of those options, such as “Choose one —.” Each
/// of those options is a mode. Modal cards printed prior to the Khans of Tarkir™ set didn’t use
/// bulleted lists for the modes; these cards have received errata in the Oracle card reference so
/// the modes do appear in a bulleted list.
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
    (
        take_the_may_answer,
        ask_for_may,
        take_the_hybrid_color_answer,
        wait_for_payment,
        resolve_effects,
    )
        .chain()
}

fn ask_for_may(
    mut resolutions: MessageMutator<stack::Resolution>,
    mut asks: MessageWriter<actions::Ask>,
    may: ResMut<stack::ResolutionMayState>,
    payment: Res<stack::ResolutionPayment>,
    lookups: stack::ResolutionLookups<'_, '_>,
    answers: rules::Rules,
) {
    let may = may.into_inner();
    let payment = payment.into_inner();
    let spells: Vec<Entity> = resolutions.read().map(|resolution| **resolution).collect();
    for spell in spells {
        bevy::log::trace!(
            target: "verdigris::118.12",
            ?spell,
            has_decision = may.decision.is_some(),
            has_payment = (**payment).is_some(),
            pending = ?may.pending,
            has_pending_effect = may.pending_effect.is_some(),
            "may check"
        );
        if may.decision.is_some()
            || (**payment).is_some()
            || may.choose_pending == Some(spell)
            || (may.pending == Some(spell) && may.pending_effect.is_none())
        {
            bevy::log::trace!(target: "verdigris::118.12", ?spell, "may check: already resolving");
            continue;
        }
        if !lookups.in_zone.get(spell).is_ok_and(|zone| answers.zones.contains(STACK, **zone)) {
            bevy::log::trace!(target: "verdigris::118.12", ?spell, "may check: not on stack");
            continue;
        }
        let fresh = may.pending_effect.is_none();
        let Some(effect) =
            may.pending_effect.clone().or_else(|| effect_of(&lookups, &answers, spell))
        else {
            bevy::log::trace!(target: "verdigris::118.12", ?spell, "may check: no effect");
            continue;
        };
        let effect = expand_for_each_may(effect, &lookups, &answers, spell, true, fresh);
        let split = may.pending_effect.is_none().then(|| effect.split_at_may()).flatten();
        let is_bare = split
            .as_ref()
            .is_some_and(|(before, _)| matches!(before.kind, terms::EffectKind::Nothing));
        if split.is_some() && !is_bare {
            bevy::log::trace!(target: "verdigris::118.12", ?spell, "may check: defer to before-instructions");
            resolutions.write(stack::Resolution(spell));
            continue;
        }
        if let Some((_, may_effect)) = split {
            may.pending_effect = Some(may_effect);
        }
        let Ok(controller) = lookups.controllers.get(spell) else {
            bevy::log::trace!(target: "verdigris::118.12", ?spell, "may check: no controller");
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
            chosen_targets_for(&lookups, spell),
            &player_targets,
            Vec::new(),
            true,
        );
        let can_perform_yes = rules::EffectPerformer.can_perform(&yes, chooser, &context);
        bevy::log::debug!(
            target: "verdigris::118.12",
            ?spell,
            ?yes,
            ?chooser,
            can_perform_yes,
            "whether the may can be accepted"
        );
        if !can_perform_yes {
            may.decision = Some(false);
            may.pending = Some(spell);
            resolutions.write(stack::Resolution(spell));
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
        let mut seen = std::collections::HashSet::new();
        let spells: Vec<Entity> = cursor
            .read(messages)
            .map(|resolution| **resolution)
            .filter(|spell| seen.insert(*spell))
            .collect();
        (spells, cursor)
    };
    world.resource_mut::<stack::ResolutionMayState>().resolutions_read = cursor;
    for spell in spells {
        let resumed_choose = {
            let may = world.resource::<stack::ResolutionMayState>();
            may.pending == Some(spell) && may.choose_rest.is_some()
        };
        let mut next: Option<logic::Effect> = None;
        let mut created: Vec<Entity> = Vec::new();
        loop {
            let held_before =
                world.resource::<stack::ResolutionMayState>().pending_effect.is_some();
            let is_later = next.is_some();
            let Some((follow_up, objects)) =
                resolve_instruction(world, spell, next.take(), &created)
            else {
                let newly_held = {
                    let may = world.resource::<stack::ResolutionMayState>();
                    is_later
                        && !held_before
                        && may.pending == Some(spell)
                        && may.pending_effect.is_some()
                };
                if newly_held {
                    bevy::log::debug!(
                        target: "verdigris::608.2d",
                        ?spell,
                        "a may later in the instructions is held: it is offered when reached"
                    );
                    world
                        .resource_mut::<Messages<stack::Resolution>>()
                        .write(stack::Resolution(spell));
                }
                break;
            };
            if !objects.is_empty() {
                created = objects;
            }
            next = Some(follow_up);
            bevy::log::trace!(target: "verdigris::608.2c", ?spell, "settle between instructions");
            rules::bevy_systems::settle_events::settle_events(world);
            if enter_created_tokens(world, &created) {
                rules::bevy_systems::settle_events::settle_events(world);
            }
        }
        bevy::log::trace!(
            target: "verdigris::608.2c",
            ?spell,
            "settle after the final instruction, before 608.2n"
        );
        rules::bevy_systems::settle_events::settle_events(world);
        if resumed_choose {
            let may = world.resource::<stack::ResolutionMayState>();
            if may.pending != Some(spell) && may.pending_effect.is_none() {
                bevy::log::trace!(
                    target: "verdigris::608.2n",
                    ?spell,
                    "held choice finished: the object leaves the stack this frame"
                );
                world.resource_mut::<Messages<stack::Resolution>>().write(stack::Resolution(spell));
            }
        }
        if world.resource::<stack::ResolutionMayState>().pending_effect.is_some() {
            break;
        }
    }
}

fn enter_created_tokens(world: &mut World, created: &[Entity]) -> bool {
    if created.is_empty() {
        return false;
    }
    let mut state = SystemState::<(Commands, zones::MoveAnnouncer)>::new(world);
    let Ok((mut commands, mut entering)) = state.get_mut(world) else {
        state.apply(world);
        return false;
    };
    let mut wrote = false;
    for token in created {
        if entering.enter_created_token(&mut commands, *token)
            == zones::CreatedTokenEntering::Entered
        {
            wrote = true;
        }
    }
    state.apply(world);
    wrote
}

fn settle_rest(
    held_rest: Option<logic::Effect>,
    then: Option<logic::Effect>,
    may: &mut stack::ResolutionMayState,
    spell: Entity,
    choose_requests: u32,
    is_spell: bool,
) -> (Option<logic::Effect>, bool) {
    let Some(rest) = held_rest else {
        if is_spell && choose_requests > 0 && then.is_none() {
            let rest = logic::Effect {
                kind: terms::EffectKind::Nothing,
                follow_ups: [None, None, None, None],
                then: None,
                target: None,
                affected: None,
                duration: terms::Duration::Instant,
                may: None,
                object: None,
            };
            if hold_choose_rest(may, spell, rest, choose_requests) {
                bevy::log::trace!(
                    target: "verdigris::608.2c",
                    ?spell,
                    choose_requests,
                    "holding resolution for an unanswered choose with no following instruction"
                );
                return (None, true);
            }
        }
        return (then, false);
    };
    if hold_choose_rest(may, spell, rest.clone(), choose_requests) {
        return (None, true);
    }
    if then.is_none() {
        return (Some(rest), false);
    }
    (then.map(|then| chain_after(then, rest)), false)
}

fn trace_done<E: Event>(
    spell: Entity,
    is_first: bool,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
    output_count: usize,
    created: usize,
    has_follow_up: bool,
) {
    trace_instruction(
        spell,
        is_first,
        effect,
        context,
        output_count,
        created,
        has_follow_up,
    );
}

fn instruction_context<'a>(
    lookups: &'a stack::ResolutionLookups<'a, 'a>,
    answers: &'a rules::Rules<'a, 'a>,
    event: &'a events::AbilityContext,
    spell: Entity,
    effect: &'a logic::Effect,
    controller: players::PlayerId,
    chosen_targets: &[Entity],
    player_targets: &'a [players::PlayerId],
    is_first: bool,
    created: &[Entity],
) -> rules::EffectContext<'a, events::AbilityContext> {
    effect_context(
        lookups,
        answers,
        event,
        spell,
        effect,
        controller,
        chosen_targets.to_vec(),
        player_targets,
        created.to_vec(),
        is_first,
    )
}

fn payment_held<E: Event>(
    answers: &rules::Rules,
    held: Option<logic::Effect>,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
    payment: &mut stack::ResolutionPayment,
    may: &mut stack::ResolutionMayState,
    spell: Entity,
    controller: players::PlayerId,
) -> bool {
    let payer = payer_for(answers, spell, held.as_ref(), controller);
    hold_payment(held, effect, context, payment, may, spell, payer)
}

fn may_waiting(may: &stack::ResolutionMayState, spell: Entity, is_first: bool) -> bool {
    is_first && may.pending == Some(spell) && may.decision.is_none() && may.choose_rest.is_none()
}

fn write_outputs<E: Event>(
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
    commands: &mut Commands,
) -> (Option<logic::Effect>, Vec<Entity>, u32, usize) {
    let mut then = None;
    let mut objects = Vec::new();
    let mut output_count = 0usize;
    let mut choose_requests = 0u32;
    let outputs = rules::EffectPerformer.perform(effect, context);
    let carried_on_an_event = outputs.iter().any(rules::EffectOutput::carries_then);
    let mut mode_follow_up = None;
    for output in outputs {
        output_count = output_count.saturating_add(1);
        if matches!(
            output,
            rules::EffectOutput::Event(
                rules::AnyEvent::RequestChoose(_)
                    | rules::AnyEvent::RequestDiscard(_)
                    | rules::AnyEvent::Search(_)
                    | rules::AnyEvent::ExileFromTop(_)
                    | rules::AnyEvent::RevealTop(_)
                    | rules::AnyEvent::LookAtTop(_)
            )
        ) {
            choose_requests = choose_requests.saturating_add(1);
        }
        if let rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(moved)) = &output
            && let Some(follow_up) = moved.then.as_deref()
            && follow_up.modes().is_some()
        {
            mode_follow_up = Some(follow_up.clone());
        }
        let (produced, next_follow_up) = output.write(commands, &[]);
        if next_follow_up.is_some() {
            then = next_follow_up;
        }
        objects.extend(produced);
    }
    let then = then.or(mode_follow_up).or_else(|| {
        let follow_up =
            (!carried_on_an_event).then(|| effect.then.as_deref().cloned()).flatten()?;
        bevy::log::trace!(
            target: "verdigris::608.2c",
            kind = ?effect.kind,
            "then follow-up runs as the next instruction"
        );
        Some(follow_up)
    });
    (then, objects, choose_requests, output_count)
}

fn take_choose_rest(may: &mut stack::ResolutionMayState, spell: Entity) -> Option<logic::Effect> {
    if may.pending != Some(spell) || may.choose_rest.is_none() {
        return None;
    }
    may.pending = None;
    may.choose_pending = None;
    may.choose_outstanding = 0;
    may.choose_rest.take()
}

fn split_choose(
    effect: logic::Effect,
    holds_may: bool,
    has_held: bool,
) -> (logic::Effect, Option<logic::Effect>) {
    if holds_may || has_held {
        return (effect, None);
    }
    match effect.split_at_choose() {
        Some((before, rest)) => (before, Some(rest)),
        None => (effect, None),
    }
}

fn hold_choose_rest(
    may: &mut stack::ResolutionMayState,
    spell: Entity,
    rest: logic::Effect,
    requests: u32,
) -> bool {
    if requests == 0 {
        return false;
    }
    may.choose_pending = Some(spell);
    may.pending = Some(spell);
    may.choose_rest = Some(rest);
    may.choose_outstanding = requests;
    true
}

fn drop_held_nothing_rest(may: &mut stack::ResolutionMayState, spell: Entity) {
    bevy::log::trace!(target: "verdigris::608.2c", ?spell, "resolve_instruction: object not on the stack");
    if may.choose_pending == Some(spell) {
        let _ = take_choose_rest(may, spell);
        may.choose_pending = None;
        may.choose_outstanding = 0;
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
        ResMut<stack::ResolutionPayment>,
        stack::ResolutionLookups,
        rules::Rules,
        Commands,
    )>::new(world);
    let Ok((mut may, mut payment, lookups, answers, mut commands)) = state.get_mut(world) else {
        state.apply(world);
        return None;
    };
    if !lookups.in_zone.get(spell).is_ok_and(|zone| answers.zones.contains(STACK, **zone)) {
        drop_held_nothing_rest(&mut may, spell);
        state.apply(world);
        return None;
    }
    let is_first = next.is_none();
    if may_waiting(&may, spell, is_first) {
        bevy::log::trace!(target: "verdigris::608.2c", ?spell, pending = ?may.pending, decision_is_some = may.decision.is_some(), choose_rest_is_some = may.choose_rest.is_some(), "resolve_instruction: may waiting");
        state.apply(world);
        return None;
    }
    let Some((effect, held_rest, holds_may, held, chosen_target, chosen_targets)) =
        instruction_effect(
            &mut may,
            &lookups,
            &answers,
            &mut commands,
            spell,
            next,
            is_first,
            created,
        )
    else {
        bevy::log::trace!(target: "verdigris::608.2c", ?spell, has_ability = lookups.abilities.get(spell).is_ok(), has_characteristics_spell_ability = answers.characteristics(spell, false).spell_ability.is_some(), decision_is_some = may.decision.is_some(), pending = ?may.pending, "resolve_instruction: instruction_effect none");
        state.apply(world);
        return None;
    };
    let Ok(controller) = lookups.controllers.get(spell) else {
        bevy::log::trace!(target: "verdigris::608.2c", ?spell, "resolve_instruction: no controller");
        state.apply(world);
        return None;
    };
    let controller = **controller;
    let context_event = events::AbilityContext {
        spell_or_ability: spell,
    };
    let player_targets = player_targets_for(&lookups, chosen_target, &effect, controller);
    let agreed = std::mem::take(&mut may.agreed);
    let context = rules::EffectContext {
        agreed,
        ..instruction_context(
            &lookups,
            &answers,
            &context_event,
            spell,
            &effect,
            controller,
            &chosen_targets,
            &player_targets,
            is_first,
            created,
        )
    };
    if payment_held(
        &answers,
        held,
        &effect,
        &context,
        &mut payment,
        &mut may,
        spell,
        controller,
    ) {
        state.apply(world);
        return None;
    }
    let (then, objects, choose_requests, output_count) =
        write_outputs(&effect, &context, &mut commands);
    let is_spell = lookups.abilities.get(spell).is_err();
    let (then, held_choose) =
        settle_rest(held_rest, then, &mut may, spell, choose_requests, is_spell);
    trace_done(
        spell,
        is_first,
        &effect,
        &context,
        output_count,
        created.len(),
        then.is_some(),
    );
    state.apply(world);
    if holds_may || held_choose {
        return None;
    }
    then.map(|follow_up| (follow_up, objects))
}

type InstructionEffect = (
    logic::Effect,
    Option<logic::Effect>,
    bool,
    Option<logic::Effect>,
    Option<Entity>,
    Vec<Entity>,
);

fn instruction_effect(
    may: &mut stack::ResolutionMayState,
    lookups: &stack::ResolutionLookups<'_, '_>,
    answers: &rules::Rules<'_, '_>,
    commands: &mut Commands,
    spell: Entity,
    next: Option<logic::Effect>,
    is_first: bool,
    created: &[Entity],
) -> Option<InstructionEffect> {
    let decision = if is_first { may.decision.take() } else { None };
    let held = may.pending_effect.take();
    let choose_rest = take_choose_rest(may, spell);
    let effect = choose_rest
        .or_else(|| held.clone())
        .or(next)
        .or_else(|| effect_of(lookups, answers, spell))?;
    let effect = expand_for_each_may(
        effect,
        lookups,
        answers,
        spell,
        is_first,
        decision.is_none() && held.is_none(),
    );
    let (effect, holds_may) = match split_held_may(&effect, decision.is_some(), held.is_some()) {
        Some((before, may_effect)) => {
            may.pending_effect = Some(may_effect);
            may.pending = Some(spell);
            (before, true)
        }
        None => (effect, false),
    };
    let effect = apply_decision(may, effect, decision)?;
    let (effect, holds_may) = if !holds_may && effect.may.is_some() && decision != Some(true) {
        may.pending_effect = Some(
            if matches!(effect.kind, terms::EffectKind::MayOrElse { .. }) {
                effect.clone()
            } else {
                effect.clone().otherwise(logic::Effect {
                    kind: terms::EffectKind::Nothing,
                    follow_ups: [None, None, None, None],
                    then: None,
                    target: None,
                    affected: None,
                    duration: terms::Duration::Instant,
                    may: None,
                    object: None,
                })
            },
        );
        may.pending = Some(spell);
        let mut nothing = effect;
        nothing.kind = terms::EffectKind::Nothing;
        nothing.follow_ups = [None, None, None, None];
        nothing.then = None;
        (nothing, true)
    } else {
        (effect, holds_may)
    };
    let (effect, held_rest) = split_choose(effect, holds_may, held.is_some());
    let (effect, chosen_target, chosen_targets) =
        expanded_effect_and_target(lookups, answers, commands, spell, effect, is_first, created)?;
    Some((
        effect,
        held_rest,
        holds_may,
        held,
        chosen_target,
        chosen_targets,
    ))
}

fn expand_for_each_may(
    effect: logic::Effect,
    lookups: &stack::ResolutionLookups<'_, '_>,
    answers: &rules::Rules<'_, '_>,
    spell: Entity,
    is_first: bool,
    may_expand: bool,
) -> logic::Effect {
    if !may_expand || effect.may.is_some() || effect.follow_ups.iter().any(Option::is_some) {
        return effect;
    }
    let (terms::EffectKind::ForEachPlayers { effect: nested, .. }
    | terms::EffectKind::ForEachObjects { effect: nested, .. }) = &effect.kind
    else {
        return effect;
    };
    if nested.may.is_none() && nested.then.is_none() {
        return effect;
    }
    let Ok(controller) = lookups.controllers.get(spell) else {
        return effect;
    };
    let controller = **controller;
    let context_event = events::AbilityContext {
        spell_or_ability: spell,
    };
    let no_players: &[players::PlayerId] = &[];
    let context = effect_context(
        lookups,
        answers,
        &context_event,
        spell,
        &effect,
        controller,
        Vec::new(),
        no_players,
        Vec::new(),
        is_first,
    );
    let bound_rounds: Vec<logic::Effect> = match &effect.kind {
        terms::EffectKind::ForEachPlayers { players, .. } => {
            let rounds = context.resolve_subject(&terms::Subject::Each(*players));
            bevy::log::trace!(
                target: "verdigris::608.2d",
                ?spell,
                ?rounds,
                "for_each: expanding one may per round"
            );
            rounds
                .iter()
                .map(|player| rules::EffectPerformer.bind_each_player(nested, *player))
                .collect()
        }
        terms::EffectKind::ForEachObjects { filter, .. } => {
            let rounds = rules::EffectPerformer.group_objects(filter, &context);
            bevy::log::trace!(
                target: "verdigris::608.2d",
                ?spell,
                ?rounds,
                "for_each over objects: expanding one may per round"
            );
            rounds
                .iter()
                .map(|object| rules::EffectPerformer.bind_each_object(nested, *object))
                .collect()
        }
        _ => return effect,
    };
    let mut rest = effect.then.clone();
    for round in bound_rounds.into_iter().rev() {
        let both = match &rest {
            Some(rest) if round.may.is_some() => {
                let mut yes = round.clone();
                yes.may = None;
                let yes = chain_after(yes, (**rest).clone());
                logic::Effect {
                    kind: terms::EffectKind::MayOrElse {
                        then: Box::new(yes),
                        otherwise: Box::new((**rest).clone()),
                    },
                    follow_ups: [None, None, None, None],
                    then: None,
                    target: round.target.clone(),
                    affected: round.affected,
                    duration: round.duration,
                    may: round.may,
                    object: round.object,
                }
            }
            Some(rest) => chain_after(round, (**rest).clone()),
            None => round,
        };
        rest = Some(Box::new(both));
    }
    rest.map_or_else(
        || logic::Effect {
            kind: terms::EffectKind::Nothing,
            follow_ups: [None, None, None, None],
            then: None,
            target: None,
            affected: None,
            duration: terms::Duration::Instant,
            may: None,
            object: None,
        },
        |effect| *effect,
    )
}

fn expanded_effect_and_target(
    lookups: &stack::ResolutionLookups<'_, '_>,
    answers: &rules::Rules<'_, '_>,
    commands: &mut Commands,
    spell: Entity,
    effect: logic::Effect,
    is_first: bool,
    created: &[Entity],
) -> Option<(logic::Effect, Option<Entity>, Vec<Entity>)> {
    let (effect, mode_target) = expand_mode(lookups, commands, spell, effect)?;
    let fused_targets = fused_targets_for(lookups, answers, commands, spell, &effect);
    let fused_target = fused_targets.as_ref().and_then(|targets| targets.first().copied());
    let spliced_or_fused = lookups.spliced_cards.get(spell).is_ok()
        || lookups.split_casts.get(spell).is_ok_and(|split| **split == terms::CastForm::Fused);
    let untargeted_part = spliced_or_fused && effect.target.is_none() && mode_target.is_none();
    let chosen_target = if untargeted_part {
        None
    } else {
        mode_target
            .or(fused_target)
            .or_else(|| chosen_target_for(lookups, spell, is_first, created))
    };
    let chosen_targets = if untargeted_part {
        Vec::new()
    } else {
        match (mode_target, fused_targets) {
            (Some(mode_target), _) => vec![mode_target],
            (None, Some(fused_targets)) => fused_targets,
            (None, None) => {
                if is_first {
                    chosen_targets_for(lookups, spell)
                } else {
                    chosen_target.into_iter().collect()
                }
            }
        }
    };
    Some((effect, chosen_target, chosen_targets))
}

fn fused_targets_for(
    lookups: &stack::ResolutionLookups<'_, '_>,
    answers: &rules::Rules<'_, '_>,
    commands: &mut Commands,
    spell: Entity,
    effect: &logic::Effect,
) -> Option<Vec<Entity>> {
    let fused = lookups.split_casts.get(spell).is_ok_and(|split| **split == terms::CastForm::Fused);
    let beyond_head = lookups.abilities.get(spell).is_err()
        && answers.characteristics(spell, false).spell_ability.is_some_and(|full| {
            let head = usize::from(full.target.is_some());
            terms::fused_target_requirements(&full).len() > head
        });
    if !fused && !beyond_head && lookups.spliced_cards.get(spell).is_err() {
        return None;
    }
    let requirement = effect.target.as_ref()?;
    let index = lookups.resolving_split.get(spell).map_or(0, |resolving| resolving.next);
    let count = usize::try_from(requirement.count).unwrap_or(usize::MAX);
    let targets = chosen_targets_for(lookups, spell);
    let required = lookups.controllers.get(spell).map_or(true, |controller| {
        answers.target_required(
            requirement,
            spell,
            **controller,
            stack::PaidAlternative::InWorld,
            stack::PaidAdditional::InWorld,
        )
    });
    if !required {
        commands.entity(spell).insert(stack::ResolvingSplit { next: index });
        return Some(Vec::new());
    }
    let slice: Vec<Entity> = if requirement.min == 0 {
        let mut collected: Vec<Entity> = Vec::new();
        let mut last = index;
        for (offset, target) in targets.iter().skip(index).enumerate() {
            if collected.len() >= count {
                break;
            }
            if fused_target_legal(answers, spell, requirement, *target) {
                collected.push(*target);
                last = index.saturating_add(offset).saturating_add(1);
            }
        }
        commands.entity(spell).insert(stack::ResolvingSplit {
            next: if collected.is_empty() { index } else { last },
        });
        collected
    } else {
        commands.entity(spell).insert(stack::ResolvingSplit {
            next: index.saturating_add(count),
        });
        targets
            .iter()
            .skip(index)
            .take(count)
            .copied()
            .filter(|target| fused_target_legal(answers, spell, requirement, *target))
            .collect()
    };
    Some(slice)
}

fn fused_target_legal(
    answers: &rules::Rules<'_, '_>,
    spell: Entity,
    requirement: &effects::Target,
    target: Entity,
) -> bool {
    if target == spell {
        return false;
    }
    let chosen =
        if answers.entities.get(target).is_ok_and(|found| found.get::<players::Player>().is_some())
        {
            terms::ObjectOrPlayer::Player(terms::PlayerId(target))
        } else {
            terms::ObjectOrPlayer::Object(target)
        };
    let context = magic_vocabulary::logic::EventWithSource {
        event: events::BecomeTarget {
            target: chosen,
            targeted_by: spell,
        },
        source: spell,
        pair: None,
    };
    answers.eval(&requirement.filter, &context, Some(target))
        && rust::Evaluator::legal(answers, &context)
}

fn chosen_targets_for(lookups: &stack::ResolutionLookups<'_, '_>, spell: Entity) -> Vec<Entity> {
    lookups.all_chosen_targets.get(spell).map_or_else(
        |_| lookups.chosen_targets.get(spell).ok().map(|chosen| **chosen).into_iter().collect(),
        |targets| targets.targets.clone(),
    )
}

fn expand_mode(
    lookups: &stack::ResolutionLookups<'_, '_>,
    commands: &mut Commands,
    spell: Entity,
    effect: logic::Effect,
) -> Option<(logic::Effect, Option<Entity>)> {
    let Some(modes) = effect.modes() else {
        return Some((effect, None));
    };
    let next = lookups.resolving_modes.get(spell).map_or(0, |resolving| resolving.next);
    let Some(chosen) = lookups.chosen_modes.get(spell).ok() else {
        bevy::log::debug!(
            target: "verdigris::700.2",
            ?spell,
            "modal effect resolves with no chosen modes stored; nothing is performed"
        );
        return None;
    };
    let Some(entry) = chosen.entries.get(next).copied() else {
        bevy::log::trace!(
            target: "verdigris::700.2",
            ?spell,
            next,
            total = chosen.entries.len(),
            "every chosen mode has been followed"
        );
        commands.entity(spell).remove::<stack::ResolvingModes>();
        return effect.then.map(|then| (*then, None));
    };
    let Some(mode_effect) = modes.modes.get(entry.mode).cloned() else {
        bevy::log::debug!(
            target: "verdigris::700.2",
            ?spell,
            mode = entry.mode,
            "chosen mode is not one of the printed modes; nothing is performed for it"
        );
        return None;
    };
    bevy::log::trace!(
        target: "verdigris::700.2",
        ?spell,
        mode = entry.mode,
        target = ?entry.target,
        "700.2: following this chosen mode"
    );
    commands.entity(spell).insert(stack::ResolvingModes {
        next: next.saturating_add(1),
    });
    let mode_effect = chain_after(mode_effect, effect.clone());
    Some((mode_effect, entry.target))
}

fn chain_after(mut head: logic::Effect, tail: logic::Effect) -> logic::Effect {
    match head.then.take() {
        Some(then) => head.then = Some(Box::new(chain_after(*then, tail))),
        None => head.then = Some(Box::new(tail)),
    }
    head
}

fn chosen_target_for(
    lookups: &stack::ResolutionLookups<'_, '_>,
    spell: Entity,
    is_first: bool,
    created: &[Entity],
) -> Option<Entity> {
    lookups
        .chosen_targets
        .get(spell)
        .ok()
        .map(|chosen| **chosen)
        .or_else(|| (!is_first).then(|| created.first().copied()).flatten())
}

fn trace_instruction<E: Event>(
    spell: Entity,
    is_first: bool,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
    output_count: usize,
    created: usize,
    has_follow_up: bool,
) {
    bevy::log::trace!(
        target: "verdigris::608.2c",
        ?spell,
        is_first,
        ?effect,
        chosen_target = ?context.chosen_target,
        battlefield_target = ?context.battlefield_target,
        source = ?context.source,
        output_count,
        created,
        has_follow_up,
        "instruction performed"
    );
}

fn split_held_may(
    effect: &logic::Effect,
    has_decision: bool,
    has_held: bool,
) -> Option<(logic::Effect, logic::Effect)> {
    if has_decision || has_held || effect.may.is_none() {
        return None;
    }
    effect.split_at_may()
}

fn apply_decision(
    may: &mut stack::ResolutionMayState,
    effect: logic::Effect,
    decision: Option<bool>,
) -> Option<logic::Effect> {
    if decision.is_some() {
        may.pending = None;
    }
    may.agreed = decision == Some(true);
    match decision {
        Some(true) => Some(the_branch_for_yes(effect)),
        Some(false) => the_branch_for_no(effect),
        None => Some(effect),
    }
}

fn hold_payment<E: Event>(
    held: Option<logic::Effect>,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
    payment: &mut stack::ResolutionPayment,
    may: &mut stack::ResolutionMayState,
    spell: Entity,
    payer: players::PlayerId,
) -> bool {
    let Some(held_effect) = held else {
        return false;
    };
    let terms::EffectKind::Pay(scaled) = &effect.kind else {
        return false;
    };
    if !matches!(&held_effect.kind, terms::EffectKind::MayOrElse { .. }) {
        return false;
    }
    let count = rules::EffectPerformer.resolve_amount(&scaled.times, context);
    let cost = scaled.cost.times(count);
    bevy::log::debug!(
        target: "verdigris::118.12",
        ?spell,
        ?payer,
        ?count,
        ?cost,
        "held: the player chose to pay this cost"
    );
    **payment = Some((spell, payer, cost));
    may.pending_effect = Some(held_effect);
    may.pending = Some(spell);
    true
}

fn take_the_hybrid_color_answer(
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
    mut payment: ResMut<stack::ResolutionPayment>,
    awaiting: Query<&stack::AwaitingHybridColor>,
) {
    for answered in answers.read() {
        let actions::Choice::Modes(choice) = &answered.choice else {
            continue;
        };
        let actions::Action::ChooseModes(modes) = &answered.answer else {
            continue;
        };
        let spell = choice.source;
        let Ok(slot) = awaiting.get(spell) else {
            continue;
        };
        let Some(mode) = modes.first().copied() else {
            continue;
        };
        let Some((first, second)) = logic::hybrid_pair(**slot) else {
            continue;
        };
        let color = if mode == 0 { first } else { second };
        let Some((held_spell, payer, cost)) = **payment else {
            continue;
        };
        if held_spell != spell {
            continue;
        }
        bevy::log::trace!(
            target: "verdigris::107.4e",
            ?spell,
            ?payer,
            slot = **slot,
            ?color,
            "107.4e: the payer chose the colour paid for this hybrid symbol"
        );
        let announced = cost.paying_one_hybrid_with(**slot, color);
        **payment = Some((spell, payer, announced));
        commands.entity(spell).remove::<stack::AwaitingHybridColor>();
    }
}

fn wait_for_payment(
    mut payment: ResMut<stack::ResolutionPayment>,
    mut may: ResMut<stack::ResolutionMayState>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut sets: ParamSet<(rules::Rules, Query<&mut cards::ManaPool>)>,
    awaiting: Query<&stack::AwaitingHybridColor>,
) {
    let Some((spell, payer, cost)) = **payment else {
        return;
    };
    let snapshot = sets.p1().get_mut(*payer).map(|pool| *pool).ok();
    let payable = snapshot.is_some_and(|pool| {
        let mut trial = pool;
        trial.pay(cost)
    });
    if !payable {
        if sets.p0().has_mana_source(payer) {
            return;
        }
        bevy::log::debug!(
            target: "verdigris::118.12",
            ?spell,
            ?payer,
            ?cost,
            "cannot pay (118.3): taking the otherwise branch"
        );
        commands.entity(spell).remove::<stack::AwaitingHybridColor>();
        may.pending = None;
        may.decision = Some(false);
        resolutions.write(stack::Resolution(spell));
        **payment = None;
        return;
    }
    let Some(pool) = snapshot else {
        return;
    };
    if awaiting.get(spell).is_ok() {
        return;
    }
    if let Some(choice) = pool.hybrid_color_question(cost, false) {
        bevy::log::trace!(
            target: "verdigris::107.4e",
            ?spell,
            ?payer,
            slot = choice.slot,
            "107.4e: both colours leave the cost payable, so the payer chooses which colour pays this hybrid symbol"
        );
        asks.write(actions::Ask(actions::Choice::Modes(actions::ModeChoice {
            player: payer,
            source: spell,
            legal: [0, 1].into_iter().collect(),
            total: 2,
            count: actions::Count::exactly(1),
        })));
        **payment = Some((spell, payer, choice.cost));
        commands.entity(spell).insert(stack::AwaitingHybridColor(choice.slot));
        return;
    }
    let paid = sets.p1().get_mut(*payer).is_ok_and(|mut pool| pool.pay(cost));
    if paid {
        bevy::log::debug!(target: "verdigris::118.12", ?spell, ?payer, ?cost, "cost paid");
        commands.entity(spell).remove::<stack::AwaitingHybridColor>();
        may.pending_effect = may.pending_effect.take().map(the_branch_for_yes);
        may.pending = None;
        may.decision = Some(true);
        resolutions.write(stack::Resolution(spell));
        **payment = None;
    }
}

fn effect_context<'a, E: Event>(
    lookups: &stack::ResolutionLookups<'_, '_>,
    answers: &'a rules::Rules<'a, 'a>,
    event: &'a E,
    spell: Entity,
    effect: &logic::Effect,
    controller: players::PlayerId,
    chosen_targets: Vec<Entity>,
    players: &'a [players::PlayerId],
    created: Vec<Entity>,
    is_first: bool,
) -> rules::EffectContext<'a, E> {
    let chosen_target = chosen_targets.first().copied();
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
    let resolving_keyword_cause = lookups
        .abilities
        .get(spell)
        .ok()
        .and_then(|ability| ability.keyword)
        .map_or(RESOLUTION_CAUSE, |keyword| rules::EventId(*keyword));
    let initial_created = lookups
        .abilities
        .get(spell)
        .ok()
        .and_then(|ability| {
            ability.event_args.arg(magic_vocabulary::card_text::effects::RESULT_OBJECTS)
        })
        .and_then(|value| match value {
            magic_vocabulary::logic::ArgValue::Entities(entities) => Some(entities),
            _ => None,
        })
        .unwrap_or_default();
    bevy::log::trace!(target: "verdigris::608.2c", spell = ?spell, source = ?source, controller = ?controller, initial_created = ?initial_created, is_first = is_first, effect_kind = ?effect.kind, "resolution effect context");
    rules::EffectContext {
        pair: lookups.abilities.get(spell).ok().and_then(|ability| ability.pair),
        agreed: false,
        source,
        controller,
        chosen_target,
        chosen_targets,
        battlefield_target,
        created: if is_first { initial_created } else { created },
        players,
        event,
        hooked: None,
        answers,
        applied: &[],
        cause: resolving_keyword_cause,
        life_lost_by_previous_effect: 0,
    }
}

fn payer_for(
    answers: &rules::Rules,
    spell: Entity,
    held: Option<&logic::Effect>,
    controller: players::PlayerId,
) -> players::PlayerId {
    may_chooser(answers, spell, held.and_then(|held| held.may), controller).unwrap_or(controller)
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

fn effect_of(
    lookups: &stack::ResolutionLookups<'_, '_>,
    answers: &rules::Rules,
    spell: Entity,
) -> Option<effects::Effect> {
    answers
        .characteristics(spell, false)
        .spell_ability
        .or_else(|| lookups.abilities.get(spell).ok().map(|ability| ability.effect.clone()))
}

fn the_branch_for_yes(effect: logic::Effect) -> logic::Effect {
    match effect.kind {
        terms::EffectKind::MayOrElse { then, .. } => {
            let mut then = *then;
            if then.may.is_none() {
                then.may = effect.may;
            }
            then
        }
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
    if matches!(
        effect.affected,
        Some(rules::Subject::One(_) | rules::Subject::Each(_))
    ) {
        let targets = resolve_player_targets(lookups, effect, controller);
        bevy::log::trace!(
            target: "verdigris::608.2c",
            chosen_target = ?chosen_target,
            targets = ?targets,
            "explicit affected wins over the chosen player target"
        );
        return targets;
    }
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
        Some(rules::Subject::One(reference)) if reference == rules::ArgRef::from(rules::YOU) => {
            vec![controller]
        }
        Some(rules::Subject::One(_) | rules::Subject::An(_)) | None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cost;
    use crate::mana;
    use crate::pt;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND, LIBRARY};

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

    #[test]
    fn cyclonic_rift_cast_normally_returns_only_the_target() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CYCLONIC_RIFT]).mana_pool(mana![1, U]).battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS, FOREST]),
        ]);
        let [rift] = game.player(p1).cards_in(HAND).exactly::<1>(CYCLONIC_RIFT)?;
        let [own_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears_1, bears_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([
            p1.cast(rift).decline().targeting(bears_1).end_turn(),
            p2.end_turn(),
        ])?;
        assert!(game.moved(bears_1).to(HAND).of(p2));
        assert!(game.card(bears_2).is_in(BATTLEFIELD).of(p2));
        assert!(game.card(own_bears).is_in(BATTLEFIELD).of(p1));
        assert!(game.card(forest).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(rift).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn path_of_peril_destroys_only_creatures_with_mana_value_two_or_less() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([PATH_OF_PERIL]).mana_pool(mana![1, B, B]),
            P2.battlefield([GRIZZLY_BEARS, GIANT_SPIDER]),
        ]);
        let [path] = game.player(p1).cards_in(HAND).exactly::<1>(PATH_OF_PERIL)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        game.play([p1.cast(path).decline().end_turn(), p2.end_turn()])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.card(spider).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(path).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn fierce_retribution_cannot_target_a_nonattacking_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FIERCE_RETRIBUTION]).mana_pool(mana![1, W]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [fierce] = game.player(p1).cards_in(HAND).exactly::<1>(FIERCE_RETRIBUTION)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let err = game.play([p1.cast(fierce).decline()]).unwrap_err();
        let [fierce_back] = game.player(p1).cards_in(HAND).exactly::<1>(FIERCE_RETRIBUTION)?;
        assert_eq!(
            err.rejection(),
            Some(&crate::actions::Rejected::NoLegalTargets {
                spell: fierce_back.into()
            })
        );
        assert!(game.moved(fierce).to(HAND).of(p1));
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        Ok(())
    }

    #[test]
    fn broken_bond_may_puts_a_land_card_from_hand_when_its_target_survives() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BROKEN_BOND, FOREST]).battlefield([DARKSTEEL_MYR]).mana_pool(mana![1, G]),
            P2,
        ]);
        let [bond] = game.player(p1).cards_in(HAND).exactly::<1>(BROKEN_BOND)?;
        let [myr] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        game.play([
            p1.cast(bond).targeting(myr).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BROKEN_BOND)?;
        Ok(())
    }

    #[test]
    fn broken_bond_declined_may_keeps_the_land_in_hand() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BROKEN_BOND, FOREST]).battlefield([DARKSTEEL_MYR]).mana_pool(mana![1, G]),
            P2,
        ]);
        let [bond] = game.player(p1).cards_in(HAND).exactly::<1>(BROKEN_BOND)?;
        let [myr] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        game.play([
            p1.cast(bond).targeting(myr).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.decline()])?;
        game.tick();
        game.tick();
        game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        Ok(())
    }

    #[test]
    fn broken_bond_destroying_its_own_target_offers_its_later_may() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BROKEN_BOND, FOREST, MOUNTAIN])
                .battlefield([CLEARWATER_GOBLET])
                .mana_pool(mana![1, G]),
            P2,
        ]);
        let [bond] = game.player(p1).cards_in(HAND).exactly::<1>(BROKEN_BOND)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        let [goblet] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CLEARWATER_GOBLET)?;
        game.play([
            p1.cast(bond).targeting(goblet).pass_priority(),
            p2.pass_priority(),
        ])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.play([p1.accept()])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.play([p1.choose([forest])])?;
        game.tick();
        game.tick();
        assert!(
            game.moved(goblet).to(GRAVEYARD).of(p1),
            "701.8a: the target is destroyed"
        );
        game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BROKEN_BOND)?;
        assert!(
            game.player(p1).cards_in(BATTLEFIELD).has(FOREST),
            "608.2c: the may's land enters the battlefield"
        );
        Ok(())
    }

    const PUMP_AND_RAZE: Card = Card {
        name: TestCardName("Pump And Raze"),
        definition: || {
            let victim =
                magic_vocabulary::card_text::target(1, magic_vocabulary::card_text::creature());
            cards::sorcery("Pump And Raze", cost![B]).spell(
                victim.clone().get(pt!(+1, +1)).until_end_of_turn()
                    & victim.gain(magic_vocabulary::keywords::flying()).until_end_of_turn()
                    & magic_vocabulary::card_text::destroy(magic_vocabulary::card_text::target(
                        1,
                        magic_vocabulary::card_text::land(),
                    )),
            )
        },
    };

    #[test]
    fn same_target_in_two_instructions_then_a_land_pumps_and_destroys_the_land() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([PUMP_AND_RAZE]).mana_pool(mana![B]).battlefield([GRIZZLY_BEARS]),
            P2.battlefield([FOREST]),
        ]);
        let [pump_and_raze] = game.player(p1).cards_in(HAND).exactly::<1>(PUMP_AND_RAZE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([p1.cast(pump_and_raze)])?;
        for _ in 0..12 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        for _ in 0..12 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.play([
            TestPlayerActions::of(p1).targeting(forest).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(bears), Some(pt!(3, 3)));
        assert!(
            game.card(bears).is_in(BATTLEFIELD).of(p1),
            "bears must survive"
        );
        assert!(game.moved(forest).to(GRAVEYARD).of(p2), "forest destroyed");
        Ok(())
    }

    #[test]
    fn a_player_who_leaves_during_a_may_question_does_not_stop_the_game() -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::builder().seed(7).players([
            P1.hand([BLOODBRAID_ELF]).mana_pool(mana![2, R, G]).library([GRIZZLY_BEARS]),
            P2,
            P3,
        ]);
        let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(BLOODBRAID_ELF)?;
        let [_bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(elf).pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        for _ in 0..20 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.pending_choice().is_some(),
            "the may question is pending"
        );

        game.play([p1.concede()])?;
        for _ in 0..300 {
            if game.turn().number > 1 {
                break;
            }
            if game.priority().holder.is_some() {
                game.pass_priority_all()?;
            } else {
                game.tick();
            }
        }

        assert_eq!(
            game.turn().number,
            2,
            "800.4a: the game goes on after the player who was asked leaves"
        );
        assert_eq!(
            game.stack().count(),
            0,
            "800.4a: the caster's spell left the game with them"
        );
        Ok(())
    }
}
