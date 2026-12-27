use std::collections::BTreeSet;

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, ParamSet, Query, ResMut};

use crate::Resolve;
use crate::actions;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::turns;
use vocabulary::logic;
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
/// `discard`, `sacrifice`. A discard/sacrifice request’s own sub-choice settles after this
/// step lets 508.1k happen (the `r701_9b` limitation). Required costs are not built here:
/// 508.1d “If a creature can’t attack unless a player pays a cost, that player is not required
/// to pay that cost” plugs in at collection as a mandatory hook for the chosen attacker plus
/// a restriction on `Attack`; 508.1’s illegal-declaration rollback (732) is not modelled
/// anywhere yet. A chosen mana cost the pool cannot pay and no mana source can cover backs
/// out instead (118.3 “A player can’t pay a cost without having the necessary resources to
/// pay it fully”; 601.2h “Unpayable costs can’t be paid”; 508.1j “Partial payments are not
/// allowed”): nothing is paid from the pool, the cost is dropped, and the
/// declaration proceeds — the same back-out `wait_for_payment` (608.2) does when a locked
/// cost has no mana source.
/// The candidate filter is read at ask time; a filter that means “didn’t choose to attack
/// with” (702.154a) has no atom yet, so a vigilance attacker is only excluded by the filter
/// the card itself writes (508.1f has already tapped a non-vigilance attacker). Candidate
/// filters are evaluated against an `AbilityContext` naming the attacker, because `YOU`
/// resolves through one (as in `perform_choose_effect`).
pub fn r508_1g_r508_1h_r508_1i_r508_1j_attack_costs() -> ScheduleConfigs<ScheduleSystem> {
    (ask_attack_costs, pay_attack_costs, pay_locked_mana_costs).chain()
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
    answers: rules::Rules,
) {
    for declared in declared.read() {
        let attacker = declared.attacker;
        if pending.iter().any(|costs| costs.attacker == attacker) {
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
            pending.push(turns::PendingAttackCost {
                attacker,
                defending: declared.player,
                player,
                costs,
                locked_mana: None,
            });
        }
    }
}

fn pay_attack_costs(
    mut answered: MessageReader<actions::Answered>,
    mut proceeds: MessageWriter<Resolve<events::Attack>>,
    mut commands: Commands,
    mut pending: ResMut<turns::PendingAttackCosts>,
    mut sets: ParamSet<(rules::Rules, Query<&mut cards::ManaPool>)>,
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
                terms::EffectKind::Choose { .. } => {
                    let answers = sets.p0();
                    let mut context = rules::EffectContext::for_event(&attack, &answers, &[], &[]);
                    context.controller = payer;
                    if let Some(then) = &effect.then {
                        let context = context.with_created(chosen.clone());
                        rules::EffectPerformer.perform_and_write(
                            then,
                            &context,
                            &mut commands,
                            &[],
                        );
                    }
                }
                terms::EffectKind::Pay(scaled) => {
                    if let Some(cost) = pay_or_lock_mana_cost(scaled, &attack, payer, &mut sets)
                        && let Some(entry) = pending.get_mut(index)
                    {
                        entry.locked_mana = Some(cost);
                    }
                }
                _ => {
                    let answers = sets.p0();
                    let source_event = events::AbilityContext {
                        spell_or_ability: attacker,
                    };
                    let mut context =
                        rules::EffectContext::for_event(&source_event, &answers, &[], &[]);
                    context.controller = payer;
                    let mut payable = effect.clone();
                    payable.may = None;
                    rules::EffectPerformer.perform_and_write(
                        &payable,
                        &context,
                        &mut commands,
                        &[],
                    );
                }
            }
        }
        let settled = pending
            .get(index)
            .is_some_and(|entry| entry.costs.is_empty() && entry.locked_mana.is_none());
        if settled {
            bevy::log::debug!(
                target: "verdigris::508.1j",
                ?attacker,
                "all chosen attack costs are paid: letting 508.1k happen"
            );
            proceeds.write(Resolve(attack));
        }
    }
}

fn pay_or_lock_mana_cost(
    scaled: &terms::ScaledCost,
    attack: &events::Attack,
    payer: players::PlayerId,
    sets: &mut ParamSet<(rules::Rules, Query<&mut cards::ManaPool>)>,
) -> Option<logic::Cost> {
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
) {
    let mut ready = Vec::new();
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
        } else if !sets.p0().has_mana_source(costs.player) {
            bevy::log::debug!(
                target: "verdigris::508.1j",
                attacker = ?costs.attacker,
                ?cost,
                "cannot pay (118.3): backing out of the locked mana cost, nothing is paid"
            );
            costs.locked_mana = None;
        } else {
            continue;
        }
        if costs.costs.is_empty() {
            ready.push(events::Attack {
                attacker: costs.attacker,
                player: costs.defending,
            });
        }
    }
    for attack in ready {
        proceeds.write(Resolve(attack));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::cards;
    use crate::testing::*;
    use crate::turns;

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
}
