use std::collections::BTreeSet;

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{
    Commands, Entity, MessageReader, MessageWriter, ParamSet, Query, Res, ResMut, With,
};

use crate::Did;
use crate::GameMut;
use crate::Resolve;
use crate::actions;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::rust;
use crate::turns;

use vocabulary::logic;
use vocabulary::logic::event::Event;
use vocabulary::terms;

const ATTACK_COST_CHOICE: terms::ChoiceId = terms::ChoiceId("508.1g/attack-cost");

/// 508.1g If there are any optional costs to attack with the chosen creatures (expressed as
/// costs a player may pay “as” a creature attacks), the active player chooses which, if any,
/// they will pay.
///
/// 508.1h If any of the chosen creatures require paying costs to attack, or if any optional
/// costs to attack were chosen, the active player determines the total cost to attack. Costs
/// may include paying mana, tapping permanents, sacrificing permanents, discarding cards, and
/// so on. Once the total cost is determined, it becomes “locked in.” If effects would change
/// the total cost after this time, ignore this change.
///
/// 508.1i If any of the costs require mana, the active player then has a chance to activate
/// mana abilities (see rule 605, “Mana Abilities”).
///
/// 508.1j Once the player has enough mana in their mana pool, they pay all costs in any order.
/// Partial payments are not allowed.
///
/// # Notes
///
/// Every chosen creature gets an entry (508.1g says the costs of "the chosen creatures" are
/// chosen, then 508.1k: "Each chosen creature … becomes an attacking creature"): 508.1k lets
/// nobody through while any entry is open, and the payment steps re-emit `Resolve<Attack>`
/// for the whole declaration once every entry has settled, so all chosen creatures become
/// attacking together before the 508.1m triggers read the other attackers (506.5, 702.83b,
/// 702.149a). A locked mana cost that is still unpaid when every player has passed backs out
/// like the unpayable one (118.3): nothing is paid and the declaration goes on, instead of
/// the step ending with the creature neither attacking nor the declaration undone. The
/// passes that backed it out do not count towards ending the step: once the declaration
/// settles they restart with the active player (508.2 “the active player gets priority”),
/// so the creatures become attacking in `DeclareAttackers` (508.1k), not a step late.
///
/// The step runs in `Attack`’s `resolved_by` chain between 508.1f and 508.1k. It collects
/// the attacker’s `Change::Hook` effects on `Attack` whose effect is a `may` (the `as_` lines,
/// 508.1g “expressed as costs a player may pay “as” a creature attacks”), asks one pick per
/// cost in written order, and holds the attacker in `turns::PendingAttackCosts` while any
/// answer is open or locked mana is unpaid, so 508.1k waits. The chosen effects are the locked
/// total (508.1h): each answer performs exactly the effect bound at ask time. Paying writes
/// the effect’s own events (`Attempt<Tap>`, a discard/sacrifice request, pool mana), so
/// replacements still see them. A non-`may` hook on `Attack` is not a cost and is ignored
/// here, as before this step (no rule performed `Attack` hooks). Payable kinds today: a
/// `Choose` selection (tap/sacrifice/exile a chosen object, paid through its `then`), `pay`,
/// `discard`, `sacrifice`. A discard cost holds the declaration (`pending_discards`) until
/// the discard is written (`Did<Discard>`, 701.9a “move it from its owner’s hand to that
/// player’s graveyard”), so 508.1j “they pay all costs” finishes before 508.1k; a payer who
/// left the game or holds no card settles it with nothing discarded. A discard the payer
/// cannot make (118.3: a “can’t discard” effect makes the whole `Discard` illegal, as
/// `r701_9b` checks it) is backed out before it counts as paid, and a payment that fails
/// afterwards settles the same way in `settle_discard_attack_costs`: the optional cost
/// (508.1g) is not paid and the declaration goes on. A sacrifice request’s own sub-choice
/// still settles after this step lets 508.1k
/// happen, although 508.1j says “they pay all costs” (the `r701_9b` limitation for
/// sacrifice requests). Two mana costs on one attacker add into the locked total
/// (508.1h “the total cost”). Required costs are not built here:
/// 508.1d “If a creature can’t attack unless a player pays a cost, that player is not required
/// to pay that cost” plugs in at collection as a mandatory hook for the chosen attacker plus
/// a restriction on `Attack`; 508.1’s illegal-declaration rollback (732) is not modelled
/// anywhere yet. A chosen mana cost the pool cannot pay and no mana source can cover backs
/// out instead (118.3 “A player can’t pay a cost without having the necessary resources to
/// pay it fully”; 601.2h “Unpayable costs can’t be paid”; 508.1j “Partial payments are not
/// allowed”): nothing is paid from the pool, the cost is dropped, and the
/// declaration proceeds — the same back-out `wait_for_payment` (608.2) does when a locked
/// cost has no mana source.
/// The candidate filter is read at ask time and again at payment: a creature tapped for an
/// earlier cost no longer matches `!tapped()` (701.26a), so it is not paid for twice even
/// though a later ask still lists it. “Didn’t choose to attack with” (702.154a) is
/// `chosen_to_attack()`, the mark `r508_1a` writes at 508.1a and `r508_1k` removes at
/// 508.1k, so a vigilance attacker is excluded while costs are paid, before it is attacking.
/// Candidate filters are evaluated against an `AbilityContext` naming the attacker, because
/// `YOU` resolves through one (as in `perform_choose_effect`).
pub fn r508_1g_r508_1h_r508_1i_r508_1j_attack_costs() -> ScheduleConfigs<ScheduleSystem> {
    (
        ask_attack_costs,
        pay_attack_costs,
        pay_locked_mana_costs,
        settle_discard_attack_costs,
        give_fresh_priority_when_declaration_settles,
    )
        .chain()
}

fn selection_candidates(
    answers: &rules::Rules,
    context: &rules::EffectContext<'_, events::Attack>,
    attacker: Entity,
    count: &terms::Amount,
    filter: &logic::Filter,
) -> Option<(BTreeSet<Entity>, u32)> {
    let wanted = rules::EffectPerformer.resolve_amount(count, context);
    let filter_event = events::AbilityContext {
        spell_or_ability: attacker,
    };
    let candidates: BTreeSet<Entity> = answers
        .entities
        .iter()
        .filter(|entity| answers.eval(filter, &filter_event, Some(entity.id())))
        .map(|entity| entity.id())
        .collect();
    (wanted > 0 && !candidates.is_empty()).then_some((candidates, wanted))
}

fn ask_attack_costs(
    mut declared: MessageReader<Resolve<events::Attack>>,
    mut asks: MessageWriter<actions::Ask>,
    mut pending: ResMut<turns::PendingAttackCosts>,
    controllers: Query<&cards::Controller>,
    attacking: Query<(), With<cards::Attacking>>,
    answers: rules::Rules,
) {
    for declared in declared.read() {
        let attacker = declared.attacker;
        if pending.iter().any(|costs| costs.attacker == attacker) {
            continue;
        }
        if attacking.get(attacker).is_ok() {
            bevy::log::debug!(target: "verdigris::508.1g", ?attacker, "already attacking (508.1k): costs were paid before this step, not again");
            continue;
        }
        let Ok(controller) = controllers.get(attacker) else {
            continue;
        };
        let player = **controller;
        let attack = events::Attack {
            attacker,
            player: declared.player,
        };
        let mut context = rules::EffectContext::for_event(&attack, &answers, &[], &[]);
        context.controller = player;
        let mut costs = Vec::new();
        let hooks = answers.hooks(&attack);
        bevy::log::debug!(
            target: "verdigris::508.1g",
            ?attacker,
            hooks = hooks.len(),
            "attack hooks for the cost step"
        );
        for (then, _) in hooks {
            let rules::Then::Effects(effects) = then;
            for effect in effects {
                if effect.may.is_none() {
                    continue;
                }
                let bound = rules::EffectPerformer.bind_then_source(&effect, attacker, None);
                match &bound.kind {
                    terms::EffectKind::Choose { count, filter, .. } => {
                        let Some((candidates, wanted)) =
                            selection_candidates(&answers, &context, attacker, count, filter)
                        else {
                            bevy::log::debug!(
                                target: "verdigris::508.1g",
                                ?attacker,
                                "optional attack cost has no legal choice: nothing to ask"
                            );
                            continue;
                        };
                        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
                            id: ATTACK_COST_CHOICE,
                            player,
                            source: Some(attacker),
                            among: actions::Candidates::Fixed(candidates),
                            count: actions::Count::up_to(wanted),
                            ordered: false,
                        })));
                        costs.push(bound);
                    }
                    terms::EffectKind::Pay(_)
                    | terms::EffectKind::Discard(_)
                    | terms::EffectKind::Sacrifice { .. }
                    | terms::EffectKind::SacrificeObject => {
                        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
                            id: ATTACK_COST_CHOICE,
                            player,
                            source: Some(attacker),
                            among: actions::Candidates::Fixed(BTreeSet::from([attacker])),
                            count: actions::Count::up_to(1),
                            ordered: false,
                        })));
                        costs.push(bound);
                    }
                    kind => {
                        bevy::log::debug!(
                            target: "verdigris::508.1g",
                            ?attacker,
                            ?kind,
                            "attack hook kind is not a payable attack cost here"
                        );
                    }
                }
            }
        }
        if !costs.is_empty() {
            bevy::log::debug!(
                target: "verdigris::508.1g",
                ?attacker,
                offered = costs.len(),
                "offering optional attack costs before 508.1k"
            );
        }
        pending.push(turns::PendingAttackCost {
            attacker,
            defending: declared.player,
            player,
            costs,
            locked_mana: None,
            pending_discards: 0,
        });
    }
}

fn payer_can_discard(
    players: &players::Players,
    answers: &rules::Rules,
    payer: players::PlayerId,
) -> bool {
    let Some(player_view) =
        players.still_in_the_game().into_iter().find(|candidate| candidate.id == payer)
    else {
        return false;
    };
    let hand: Vec<Entity> = player_view.hand().into_iter().map(|card| *card).collect();
    !hand.is_empty()
        && rust::Evaluator::legal(
            answers,
            &events::Discard {
                cards: hand,
                cause: events::Discard::ID,
            },
        )
}

fn perform_attack_cost_payment(
    effect: &logic::Effect,
    attacker: Entity,
    payer: players::PlayerId,
    sets: &mut ParamSet<(rules::Rules, Query<&mut cards::ManaPool>)>,
    commands: &mut Commands,
    players: &players::Players,
) -> bool {
    let answers = sets.p0();
    let source_event = events::AbilityContext {
        spell_or_ability: attacker,
    };
    let mut context = rules::EffectContext::for_event(&source_event, &answers, &[], &[]);
    context.controller = payer;
    let discard_count = match &effect.kind {
        terms::EffectKind::Discard(amount) => {
            Some(rules::EffectPerformer.resolve_amount(amount, &context))
        }
        _ => None,
    };
    if discard_count == Some(0)
        || discard_count.is_some_and(|_| !payer_can_discard(players, &answers, payer))
    {
        bevy::log::debug!(
            target: "verdigris::508.1j",
            ?attacker,
            "discard cost cannot be paid (118.3): backing out, nothing is discarded"
        );
        return false;
    }
    let mut payable = effect.clone();
    payable.may = None;
    rules::EffectPerformer.perform_and_write(&payable, &context, commands, &[]);
    discard_count.is_some()
}

fn pay_attack_costs(
    mut answered: MessageReader<actions::Answered>,
    mut proceeds: MessageWriter<Resolve<events::Attack>>,
    mut commands: Commands,
    mut pending: ResMut<turns::PendingAttackCosts>,
    mut sets: ParamSet<(rules::Rules, Query<&mut cards::ManaPool>)>,
    players: players::Players,
) {
    for answer in answered.read() {
        let actions::Choice::Pick(choice) = &answer.choice else {
            continue;
        };
        if choice.id != ATTACK_COST_CHOICE {
            continue;
        }
        let Some(attacker) = choice.source else {
            continue;
        };
        let actions::Action::Choose(chosen) = &answer.answer else {
            continue;
        };
        let Some(index) =
            pending.iter().position(|costs| costs.attacker == attacker && !costs.costs.is_empty())
        else {
            continue;
        };
        let Some(entry) = pending.get_mut(index) else {
            continue;
        };
        let effect = entry.costs.remove(0);
        let defending = entry.defending;
        let payer = entry.player;
        let attack = events::Attack {
            attacker,
            player: defending,
        };
        if !chosen.is_empty() {
            match &effect.kind {
                terms::EffectKind::Choose { filter, .. } => pay_chosen_attack_cost(
                    &effect,
                    filter,
                    chosen,
                    attacker,
                    payer,
                    &attack,
                    &mut sets,
                    &mut commands,
                ),
                terms::EffectKind::Pay(scaled) => {
                    if let Some(cost) = pay_or_lock_mana_cost(scaled, &attack, payer, &mut sets)
                        && let Some(entry) = pending.get_mut(index)
                    {
                        let total =
                            entry.locked_mana.map_or(cost, |locked| locked.increased_by(cost));
                        entry.locked_mana = Some(total);
                    }
                }
                _ => {
                    if perform_attack_cost_payment(
                        &effect,
                        attacker,
                        payer,
                        &mut sets,
                        &mut commands,
                        &players,
                    ) {
                        entry.pending_discards = entry.pending_discards.saturating_add(1);
                    }
                }
            }
        }
        let declaration_settled = !pending.is_empty()
            && pending.iter().all(|entry| {
                entry.costs.is_empty() && entry.locked_mana.is_none() && entry.pending_discards == 0
            });
        if declaration_settled {
            bevy::log::debug!(
                target: "verdigris::508.1j",
                ?attacker,
                "every chosen creature's attack costs are settled: letting 508.1k happen for all"
            );
            let attacks: Vec<events::Attack> = pending
                .iter()
                .map(|entry| events::Attack {
                    attacker: entry.attacker,
                    player: entry.defending,
                })
                .collect();
            for attack in attacks {
                proceeds.write(Resolve(attack));
            }
        }
    }
}

fn pay_chosen_attack_cost(
    effect: &logic::Effect,
    filter: &logic::Filter,
    chosen: &[Entity],
    attacker: Entity,
    payer: players::PlayerId,
    attack: &events::Attack,
    sets: &mut ParamSet<(rules::Rules, Query<&mut cards::ManaPool>)>,
    commands: &mut Commands,
) {
    let answers = sets.p0();
    let filter_event = events::AbilityContext {
        spell_or_ability: attacker,
    };
    let payable: Vec<Entity> = chosen
        .iter()
        .copied()
        .filter(|entity| answers.eval(filter, &filter_event, Some(*entity)))
        .collect();
    if payable.len() != chosen.len() {
        bevy::log::debug!(
            target: "verdigris::508.1g",
            ?attacker,
            chosen = ?chosen,
            payable = ?payable,
            "chosen creature no longer matches the cost filter at payment: not paid for"
        );
    }
    let mut context = rules::EffectContext::for_event(attack, &answers, &[], &[]);
    context.controller = payer;
    if let Some(then) = &effect.then
        && !payable.is_empty()
    {
        let context = context.with_created(payable);
        rules::EffectPerformer.perform_and_write(then, &context, commands, &[]);
    }
}

fn pay_or_lock_mana_cost(
    scaled: &terms::ScaledCost,
    attack: &events::Attack,
    payer: players::PlayerId,
    sets: &mut ParamSet<(rules::Rules, Query<&mut cards::ManaPool>)>,
) -> Option<logic::Mana> {
    let (cost, has_source) = {
        let answers = sets.p0();
        let mut context = rules::EffectContext::for_event(attack, &answers, &[], &[]);
        context.controller = payer;
        let count = rules::EffectPerformer.resolve_amount(&scaled.times, &context);
        let cost = scaled.cost.times(count);
        (cost, answers.has_mana_source(payer))
    };
    let paid = sets.p1().get_mut(*payer).is_ok_and(|mut pool| pool.pay(cost));
    if paid {
        return None;
    }
    if has_source {
        bevy::log::debug!(
            target: "verdigris::508.1i",
            attacker = ?attack.attacker,
            ?cost,
            has_source,
            "mana not in the pool: locking the cost for the mana-ability chance"
        );
        Some(cost)
    } else {
        bevy::log::debug!(
            target: "verdigris::508.1i",
            attacker = ?attack.attacker,
            ?cost,
            has_source,
            "cannot pay (118.3): backing out of the chosen mana cost, nothing is paid"
        );
        None
    }
}

fn pay_locked_mana_costs(
    mut pending: ResMut<turns::PendingAttackCosts>,
    mut sets: ParamSet<(rules::Rules, Query<&mut cards::ManaPool>)>,
    mut proceeds: MessageWriter<Resolve<events::Attack>>,
    players: players::Players,
    turn_state: Res<turns::TurnState>,
) {
    let turn_state = turn_state.into_inner();
    let still_in_the_game = players.still_in_the_game();
    let all_players_passed = !still_in_the_game.is_empty()
        && still_in_the_game.iter().all(|player| turn_state.priority.has_passed(player.id));
    let mut settled_any = false;
    for costs in pending.iter_mut() {
        let Some(cost) = costs.locked_mana else {
            continue;
        };
        let paid = sets.p1().get_mut(*costs.player).is_ok_and(|mut pool| pool.pay(cost));
        if paid {
            bevy::log::debug!(
                target: "verdigris::508.1j",
                attacker = ?costs.attacker,
                ?cost,
                "locked mana cost paid after the mana-ability chance"
            );
            costs.locked_mana = None;
            settled_any = true;
        } else if !sets.p0().has_mana_source(costs.player) || all_players_passed {
            bevy::log::debug!(
                target: "verdigris::508.1j",
                attacker = ?costs.attacker,
                ?cost,
                all_players_passed,
                "cannot pay (118.3, or every player has passed): backing out of the locked \
                 mana cost, nothing is paid"
            );
            costs.locked_mana = None;
            settled_any = true;
        }
    }
    let declaration_settled = settled_any
        && !pending.is_empty()
        && pending.iter().all(|entry| {
            entry.costs.is_empty() && entry.locked_mana.is_none() && entry.pending_discards == 0
        });
    if declaration_settled {
        let attacks: Vec<events::Attack> = pending
            .iter()
            .map(|entry| events::Attack {
                attacker: entry.attacker,
                player: entry.defending,
            })
            .collect();
        for attack in attacks {
            proceeds.write(Resolve(attack));
        }
    }
}

fn settle_discard_attack_costs(
    mut did_discards: MessageReader<Did<events::Discard>>,
    mut pending: ResMut<turns::PendingAttackCosts>,
    mut proceeds: MessageWriter<Resolve<events::Attack>>,
    owners: Query<&cards::Owner>,
    players: players::Players,
    answers: rules::Rules,
) {
    let mut settled_any = false;
    for did in did_discards.read() {
        let Some(card) = did.cards.first() else {
            continue;
        };
        let Ok(owner) = owners.get(*card) else {
            continue;
        };
        let Some(entry) =
            pending.iter_mut().find(|entry| entry.pending_discards > 0 && entry.player == **owner)
        else {
            continue;
        };
        entry.pending_discards = entry.pending_discards.saturating_sub(1);
        settled_any = true;
        bevy::log::debug!(
            target: "verdigris::508.1j",
            attacker = ?entry.attacker,
            remaining = entry.pending_discards,
            "discard attack cost paid (701.9a): the declaration may go on once every cost is paid"
        );
    }
    let still_in_the_game = players.still_in_the_game();
    for entry in pending.iter_mut() {
        if entry.pending_discards == 0 {
            continue;
        }
        let payer = still_in_the_game.iter().find(|player| player.id == entry.player);
        let nothing_to_discard =
            payer.is_none() || !payer_can_discard(&players, &answers, entry.player);
        if nothing_to_discard {
            bevy::log::debug!(
                target: "verdigris::508.1j",
                attacker = ?entry.attacker,
                payer_still_in_the_game = payer.is_some(),
                "no discard can happen (701.9b): the declaration may go on with nothing discarded"
            );
            entry.pending_discards = 0;
            settled_any = true;
        }
    }
    let declaration_settled = settled_any
        && !pending.is_empty()
        && pending.iter().all(|entry| {
            entry.costs.is_empty() && entry.locked_mana.is_none() && entry.pending_discards == 0
        });
    if declaration_settled {
        let attacks: Vec<events::Attack> = pending
            .iter()
            .map(|entry| events::Attack {
                attacker: entry.attacker,
                player: entry.defending,
            })
            .collect();
        for attack in attacks {
            proceeds.write(Resolve(attack));
        }
    }
}

fn give_fresh_priority_when_declaration_settles(
    pending: Res<turns::PendingAttackCosts>,
    mut game: GameMut,
) {
    let pending = pending.into_inner();
    let declaration_settled = !pending.is_empty()
        && pending.iter().all(|entry| {
            entry.costs.is_empty() && entry.locked_mana.is_none() && entry.pending_discards == 0
        });
    if declaration_settled && game.have_all_players_passed_in_succession() {
        bevy::log::debug!(
            target: "verdigris::508.2",
            "the declaration is settled (508.1k): the passes that settled it do not end the step, the active player gets priority"
        );
        game.give_priority_to_active_player();
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::cards;
    use crate::prelude::*;
    use crate::testing::*;
    use crate::turns;

    const TEST_TWO_MANA_COST_ATTACKER: Card = Card {
        name: TestCardName("Test Two Mana Cost Attacker"),
        definition: || {
            card! {
                cards::creature("Test Two Mana Cost Attacker", cost![2, R], pt!(2, 2));
                as_(THIS.provided(ATTACK), YOU.may(pay(cost![1]))),
                as_(THIS.provided(ATTACK), YOU.may(pay(cost![1]))),
            }
        },
    };

    const TEST_DISCARD_COST_ATTACKER: Card = Card {
        name: TestCardName("Test Discard Cost Attacker"),
        definition: || {
            card! {
                cards::creature("Test Discard Cost Attacker", cost![2, R], pt!(2, 2));
                as_(THIS.provided(ATTACK), YOU.may(discard(1))),
            }
        },
    };

    #[test]
    fn optional_tap_cost_is_chosen_and_paid_before_the_creature_attacks() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TEST_ATTACK_COST_TAPPER, GRIZZLY_BEARS]), P2]);
        let [tapper] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_ATTACK_COST_TAPPER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([tapper]),
        ])?;
        assert!(
            !game.is_attacking(tapper),
            "508.1g: the optional cost is chosen before the creature becomes attacking (508.1k)"
        );
        assert!(!game.is_tapped(bears), "508.1j: the cost is not paid yet");
        assert_eq!(
            game.life(p1),
            20,
            "508.3a: no attack trigger before attacking"
        );

        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;

        assert!(game.is_tapped(bears), "508.1j: the chosen cost is paid");
        assert!(
            game.is_attacking(tapper),
            "508.1k: only then it becomes attacking"
        );
        assert!(game.is_tapped(tapper), "508.1f: declaring tapped it");
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.life(p1),
            21,
            "508.3a: the attack trigger fires after paying"
        );
        Ok(())
    }

    #[test]
    fn declining_the_tap_cost_still_attacks() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TEST_ATTACK_COST_TAPPER, GRIZZLY_BEARS]), P2]);
        let [tapper] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_ATTACK_COST_TAPPER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([tapper]),
        ])?;

        game.act(p1, actions::Action::Choose(vec![]))?;

        assert!(game.is_attacking(tapper), "508.1g: declining pays nothing");
        assert!(!game.is_tapped(bears));
        Ok(())
    }

    #[test]
    fn two_optional_costs_on_one_creature_each_ask_and_pay() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_ATTACK_COST_TWICE, GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2,
        ]);
        let [twice] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_ATTACK_COST_TWICE)?;
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([twice]),
        ])?;
        assert!(
            !game.is_attacking(twice),
            "508.1g: both costs are chosen first"
        );

        game.act(p1, actions::Action::Choose(vec![bears_1.into()]))?;
        assert!(game.is_tapped(bears_1), "508.1j: the first cost is paid");
        assert!(
            !game.is_attacking(twice),
            "508.1k: the second cost is still open"
        );

        game.act(p1, actions::Action::Choose(vec![bears_2.into()]))?;
        assert!(
            game.is_tapped(bears_2),
            "702.154d shape: the second instance pays its own"
        );
        assert!(
            game.is_attacking(twice),
            "508.1k: attacking after both costs"
        );
        Ok(())
    }

    #[test]
    fn a_land_can_be_tapped_for_mana_before_the_cost_is_paid() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_ATTACK_COST_PAYER, GRIZZLY_BEARS, FOREST]),
            P2,
        ]);
        let [payer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_ATTACK_COST_PAYER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([payer]),
        ])?;

        game.act(p1, actions::Action::Choose(vec![payer.into()]))?;
        assert!(
            !game.is_attacking(payer),
            "508.1i: with no mana in the pool the declaration waits for mana abilities"
        );

        game.play([
            p1.activate_ability(forest.mana_ability(cards::ManaType::from(cards::Color::Green)))
        ])?;
        assert!(game.is_tapped(forest), "508.1i: the land taps for mana");

        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "508.1j: the mana is paid"
        );
        assert!(game.is_tapped(bears), "508.1j: the tap cost is paid");
        assert!(
            game.is_attacking(payer),
            "508.1k: attacking after the costs are paid"
        );
        Ok(())
    }

    #[test]
    fn saying_yes_to_an_unpayable_mana_cost_backs_out_and_the_creature_attacks() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TEST_ATTACK_COST_PAYER, GRIZZLY_BEARS]), P2]);
        let [payer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_ATTACK_COST_PAYER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([payer]),
        ])?;

        game.act(p1, actions::Action::Choose(vec![payer.into()]))?;
        assert!(
            !game.is_attacking(payer),
            "508.1g: the tap cost is still open after the mana answer"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "601.2h: unpayable costs can't be paid, and partial payments are not allowed"
        );

        game.act(p1, actions::Action::Choose(vec![]))?;
        assert!(
            game.is_attacking(payer),
            "118.3: with no mana source the locked mana cost backs out and the declaration proceeds"
        );
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        Ok(())
    }

    #[test]
    fn locked_mana_cost_never_paid_backs_out_and_the_creature_attacks() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TEST_ATTACK_COST_PAYER, FOREST]), P2]);
        let [payer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_ATTACK_COST_PAYER)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([payer]),
        ])?;

        game.act(p1, actions::Action::Choose(vec![payer.into()]))?;
        game.act(p1, actions::Action::Choose(vec![]))?;
        assert!(
            !game.is_attacking(payer),
            "508.1i: the locked mana cost waits for the mana-ability chance"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();

        assert!(
            game.is_attacking(payer),
            "508.1j/118.3: with the mana cost backed out the creature attacks and nothing was paid"
        );
        assert!(!game.is_tapped(forest));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn locked_mana_cost_never_paid_becomes_attacking_in_declare_attackers_step() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TEST_ATTACK_COST_PAYER, FOREST]), P2]);
        let [payer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_ATTACK_COST_PAYER)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([payer]),
        ])?;

        game.act(p1, actions::Action::Choose(vec![payer.into()]))?;
        game.act(p1, actions::Action::Choose(vec![]))?;
        assert!(
            !game.is_attacking(payer),
            "508.1i: the locked mana cost waits for the mana-ability chance"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();

        assert_eq!(
            game.turn().step,
            turns::Step::DeclareAttackers,
            "508.1k: the creature becomes attacking as part of the declaration, in DeclareAttackers"
        );
        assert!(
            game.is_attacking(payer),
            "508.1k: attacking in DeclareAttackers once the locked mana cost has backed out"
        );
        assert!(!game.is_tapped(forest));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn two_mana_costs_on_one_attacker_lock_in_the_total_cost() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_TWO_MANA_COST_ATTACKER, FOREST, FOREST]),
            P2,
        ]);
        let [attacker] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_TWO_MANA_COST_ATTACKER)?;
        let [forest_1, forest_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([attacker]),
        ])?;

        game.act(p1, actions::Action::Choose(vec![attacker.into()]))?;
        game.act(p1, actions::Action::Choose(vec![attacker.into()]))?;
        game.play([
            p1.activate_ability(forest_1.mana_ability(cards::ManaType::from(cards::Color::Green)))
        ])?;
        game.tick();
        assert!(
            !game.is_attacking(attacker),
            "508.1h: the locked-in total is two mana, so one mana paid is not enough"
        );

        game.play([
            p1.activate_ability(forest_2.mana_ability(cards::ManaType::from(cards::Color::Green)))
        ])?;
        game.tick();
        assert!(
            game.is_attacking(attacker),
            "508.1j: attacking once the whole locked-in cost is paid"
        );
        Ok(())
    }

    #[test]
    fn discard_attack_cost_is_paid_before_the_creature_becomes_attacking() -> TestResult {
        use crate::HAND;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS, LIGHTNING_BOLT]).battlefield([TEST_DISCARD_COST_ATTACKER]),
            P2,
        ]);
        let [attacker] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_DISCARD_COST_ATTACKER)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([attacker]),
        ])?;

        game.act(p1, actions::Action::Choose(vec![attacker.into()]))?;
        assert!(
            !game.is_attacking(attacker),
            "508.1j: the discard cost is paid before the creature becomes attacking (508.1k)"
        );

        game.play([p1.discard([bears])])?;
        game.tick();
        assert!(game.is_attacking(attacker));
        assert!(game.moved(bears).to(crate::GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn an_attack_cost_the_payer_cannot_discard_for_is_not_paid() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]).battlefield([TEST_DISCARD_COST_ATTACKER, TEST_CANT_DISCARD]),
            P2,
        ]);
        let [attacker] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_DISCARD_COST_ATTACKER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([attacker]),
        ])?;
        game.act(p1, actions::Action::Choose(vec![attacker.into()]))?;
        for _ in 0..100 {
            if game.is_attacking(attacker) {
                break;
            }
            if game.priority().holder.is_some() {
                game.pass_priority_all()?;
            } else {
                game.tick();
            }
        }
        assert!(
            game.is_attacking(attacker),
            "508.1g/118.3: the optional discard cost cannot be paid, so it is not paid and the creature attacks"
        );
        Ok(())
    }

    #[test]
    fn an_attack_cost_the_payer_cannot_discard_for_is_not_paid_with_two_attackers() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS, LIGHTNING_BOLT]).battlefield([
                TEST_DISCARD_COST_ATTACKER,
                GRIZZLY_BEARS,
                TEST_CANT_DISCARD,
            ]),
            P2,
        ]);
        let [attacker] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_DISCARD_COST_ATTACKER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([attacker, bears]),
        ])?;
        game.act(p1, actions::Action::Choose(vec![attacker.into()]))?;
        for _ in 0..100 {
            if game.turn().step != turns::Step::DeclareAttackers {
                break;
            }
            if game.priority().holder.is_some() {
                game.pass_priority_all()?;
            } else {
                game.tick();
            }
        }
        assert_ne!(
            game.turn().step,
            turns::Step::DeclareAttackers,
            "508.1g/118.3: the unpayable discard cost backs out and the step ends"
        );
        assert!(game.is_attacking(attacker));
        assert!(game.is_attacking(bears));
        Ok(())
    }
}
