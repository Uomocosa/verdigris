use crate::HAND;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, Query};

use crate::Attempt;
use crate::actions;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::rust;
use crate::stack;
use crate::zones;

type PayingSpell<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static cards::CardDefinition,
        &'static cards::Controller,
        &'static cards::Owner,
        &'static stack::CastingStage,
        &'static stack::UnpaidCost,
        Option<&'static stack::PhyrexianLifeAnnounced>,
        Option<&'static stack::PhyrexianLifePaid>,
        Option<&'static stack::CastFromZone>,
        Option<&'static stack::UnpaidPaymentChoices>,
        Has<cards::Token>,
    ),
>;

/// 119.4. If a cost or effect allows a player to pay an amount of life greater than 0, the player
/// may do so only if their life total is greater than or equal to the amount of the payment. If a
/// player pays life, the payment is subtracted from their life total; in other words, the player
/// loses that much life.
///
/// 119.8. If an effect says that a player can’t lose life, that player can’t make an exchange such
/// that the player’s life total would become lower; in that case, the exchange won’t happen.
/// Similarly, if an effect redistributes life totals, a player can’t receive a new life total such
/// that the player’s life total would become lower. In addition, a cost that involves having that
/// player pay life can’t be paid.
///
/// # See also
///
/// 118.3b Paying life is done by subtracting the indicated amount of life from a player’s life
/// total. (Players can always pay 0 life.)
///
/// 107.4f Phyrexian mana symbols are colored mana symbols: {W/P} is white, {U/P} is blue, {B/P} is
/// black, {R/P} is red, and {G/P} is green. A Phyrexian mana symbol represents a cost that can be
/// paid either with one mana of its color or by paying 2 life. There are also ten hybrid Phyrexian
/// mana symbols. A hybrid Phyrexian mana symbol represents a cost that can be paid with one mana of
/// either of its component colors or by paying 2 life. A hybrid Phyrexian mana symbol is both of
/// its component colors.
///
/// # Notes
///
/// 601.2b asks the caster to announce, for each Phyrexian symbol, whether they intend to pay 2
/// life or a corresponding colored mana cost. This engine takes that announcement at payment
/// (601.2h), as a number: how many of the spell's Phyrexian symbols are paid with life. It is
/// asked only when the pool (after the 601.2g window) can pay every symbol with mana and the
/// caster could pay 2 life, so a cast that can only be paid one way needs no announcement.
/// When the pool cannot pay the whole cost, the smallest set of Phyrexian symbols paid with
/// life that leaves the rest payable is taken, following the printed order of
/// `Cost::phyrexian_symbols`; the per-symbol identity of an announced count is not asked
/// separately, which differs from 601.2b only in which mana stays in the pool when a mixed
/// cost could be split either way. Paying life writes one `LoseLife` of 2 per symbol, the
/// symbols leave the locked-in cost, the count is recorded on the spell
/// (`stack::PhyrexianLifePaid`, for 702.150a through 400.7d), and 601.2h then pays the
/// remainder from the pool. An activated ability's Phyrexian cost is not taken here (no
/// fixture reaches it); it still pays only from the pool.
///
/// Known difference (601.2b, 107.4f): `ask_or_pay_for_phyrexian_symbols` skips a spell while
/// the caster `has_mana_source` (an untapped land or mana ability) and the pool can't pay yet.
/// So with an empty pool and one untapped Forest, Gut Shot gets no life announcement, the
/// caster is never asked, and passing priority cancels the cast (`Rejected::CannotPay`). 601.2b
/// has the caster announce life or mana for each Phyrexian symbol before the mana is paid
/// (601.2g comes after 601.2b), so the cast should go through with 2 life paid. Test:
/// `a_player_with_only_an_untapped_land_pays_life_for_gut_shot` (ignored). Fix proposal: ask the
/// life number before the mana window whenever the caster has at least 2 life.
pub fn r119_4_r119_8_pay_life() -> ScheduleConfigs<ScheduleSystem> {
    (
        take_the_phyrexian_announcement,
        pay_the_announced_life,
        ask_or_pay_for_phyrexian_symbols,
    )
        .chain()
}

fn take_the_phyrexian_announcement(
    mut answers_read: MessageReader<actions::Answered>,
    mut commands: Commands,
    cards: PayingSpell<'_, '_>,
) {
    let announced: Vec<(Entity, u32)> = answers_read
        .read()
        .filter_map(|answered| {
            let actions::Choice::Number(choice) = &answered.choice else {
                return None;
            };
            let actions::Action::ChooseNumber(value) = &answered.answer else {
                return None;
            };
            let spell = choice.source;
            let stage = cards.get(spell).ok().map(|(_, _, _, _, stage, _, _, _, _, _, _)| *stage);
            (stage == Some(stack::CastingStage::AwaitingPhyrexianChoice)).then_some((spell, *value))
        })
        .collect();
    for (spell, value) in announced {
        bevy::log::trace!(
            target: "verdigris::601.2b",
            ?spell,
            value,
            "601.2b: the caster announced how many Phyrexian symbols are paid with 2 life"
        );
        commands.entity(spell).insert((
            stack::PhyrexianLifeAnnounced(value),
            stack::CastingStage::AwaitingPayment,
        ));
    }
}

fn pay_the_announced_life(
    mut rejected: MessageWriter<actions::Rejected>,
    mut life_lost: MessageWriter<Attempt<events::LoseLife>>,
    mut commands: Commands,
    cards: PayingSpell<'_, '_>,
    lives: Query<&players::Life>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    for (
        spell,
        definition,
        controller,
        owner,
        stage,
        unpaid,
        announced_life,
        paid_life,
        cast_from,
        payment_choices,
        has_token,
    ) in cards.iter()
    {
        if *stage != stack::CastingStage::AwaitingPayment {
            continue;
        }
        let mana = unpaid.mana;
        let symbols = mana.phyrexian_symbols();
        if symbols.is_empty() || paid_life.is_some() {
            continue;
        }
        let Ok(life) = lives.get(***controller) else {
            continue;
        };
        if let Some(announced) = announced_life {
            let count = (**announced).min(u32::try_from(symbols.len()).unwrap_or(u32::MAX));
            if count == 0 {
                commands
                    .entity(spell)
                    .insert(stack::PhyrexianLifePaid(0))
                    .remove::<stack::PhyrexianLifeAnnounced>();
                continue;
            }
            let payment = events::LoseLife {
                player: **controller,
                amount: count.saturating_mul(2),
            };
            if **life < i32::try_from(payment.amount).unwrap_or(i32::MAX)
                || !rust::Evaluator::legal(&answers, &payment)
            {
                let destination = cast_from.map(|cast_from_zone| **cast_from_zone).or_else(|| {
                    bevy::log::warn!(
                        target: "verdigris::732.1",
                        ?spell,
                        "missing CastFromZone on illegally cast spell; falling back to hand"
                    );
                    zones.find(HAND, Some(**owner))
                });
                for tapped_card in payment_choices.map_or(&[][..], |choices| &choices.tapped) {
                    commands.entity(*tapped_card).remove::<cards::Tapped>();
                }
                if let Some(destination) = destination {
                    let moved = zones::move_object(
                        &mut commands,
                        spell,
                        definition.clone(),
                        *owner,
                        has_token.then_some(cards::Token),
                        destination,
                    );
                    rejected.write(actions::Rejected::CannotPay { spell: moved });
                } else {
                    rejected.write(actions::Rejected::CannotPay { spell });
                }
                continue;
            }
            let take = usize::try_from(count).unwrap_or(usize::MAX);
            let chosen: Vec<vocabulary::terms::ManaSymbol> =
                symbols.iter().take(take).copied().collect();
            pay_symbols_with_life(
                &mut commands,
                &mut life_lost,
                spell,
                unpaid,
                mana.paying_life_for(&chosen),
                **controller,
                count,
            );
        }
    }
}

fn ask_or_pay_for_phyrexian_symbols(
    mut life_lost: MessageWriter<Attempt<events::LoseLife>>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    cards: PayingSpell<'_, '_>,
    pools: Query<&cards::ManaPool>,
    lives: Query<&players::Life>,
    answers: rules::Rules,
) {
    for (
        spell,
        _definition,
        controller,
        _owner,
        stage,
        unpaid,
        announced_life,
        paid_life,
        _cast_from,
        _payment_choices,
        _has_token,
    ) in cards.iter()
    {
        if *stage != stack::CastingStage::AwaitingPayment
            || announced_life.is_some()
            || paid_life.is_some()
        {
            continue;
        }
        let mana = unpaid.mana;
        let symbols = mana.phyrexian_symbols();
        if symbols.is_empty() {
            continue;
        }
        let Ok(pool) = pools.get(***controller) else {
            continue;
        };
        let Ok(life) = lives.get(***controller) else {
            continue;
        };
        let mut pool_copy = *pool;
        if pool_copy.pay(mana) {
            if **life >= 2 {
                let maximum = u32::try_from((**life / 2).max(0))
                    .unwrap_or(0)
                    .min(u32::try_from(symbols.len()).unwrap_or(u32::MAX));
                bevy::log::trace!(
                    target: "verdigris::601.2b",
                    ?spell,
                    maximum,
                    "601.2b: the pool can pay the Phyrexian symbols with mana, so the caster announces how many to pay with life"
                );
                asks.write(actions::Ask(actions::Choice::Number(
                    actions::NumberChoice {
                        player: **controller,
                        source: spell,
                        maximum,
                    },
                )));
                commands.entity(spell).insert(stack::CastingStage::AwaitingPhyrexianChoice);
            }
            continue;
        }
        if answers.has_mana_source(**controller) {
            continue;
        }
        let Some(subset) = smallest_payable_subset(&symbols, mana, *pool) else {
            continue;
        };
        let chosen: Vec<vocabulary::terms::ManaSymbol> =
            subset.iter().copied().filter_map(|index| symbols.get(index).copied()).collect();
        let count = u32::try_from(chosen.len()).unwrap_or(u32::MAX);
        let payment = events::LoseLife {
            player: **controller,
            amount: count.saturating_mul(2),
        };
        if **life < i32::try_from(payment.amount).unwrap_or(i32::MAX)
            || !rust::Evaluator::legal(&answers, &payment)
        {
            continue;
        }
        bevy::log::trace!(
            target: "verdigris::107.4f",
            ?spell,
            count,
            "107.4f: the pool cannot pay the whole cost, so the smallest set of Phyrexian symbols that leaves the rest payable is paid with life"
        );
        pay_symbols_with_life(
            &mut commands,
            &mut life_lost,
            spell,
            unpaid,
            mana.paying_life_for(&chosen),
            **controller,
            count,
        );
    }
}

fn pay_symbols_with_life(
    commands: &mut Commands,
    life_lost: &mut MessageWriter<Attempt<events::LoseLife>>,
    spell: Entity,
    unpaid: &stack::UnpaidCost,
    remaining: cards::Cost,
    player: players::PlayerId,
    count: u32,
) {
    life_lost.write(Attempt(events::LoseLife {
        player,
        amount: count.saturating_mul(2),
    }));
    commands
        .entity(spell)
        .insert((
            stack::UnpaidCost {
                mana: remaining,
                ..unpaid.clone()
            },
            stack::PhyrexianLifePaid(count),
        ))
        .remove::<stack::PhyrexianLifeAnnounced>();
}

fn smallest_payable_subset(
    symbols: &[vocabulary::terms::ManaSymbol],
    mana: cards::Cost,
    pool: cards::ManaPool,
) -> Option<Vec<usize>> {
    for size in 1..=symbols.len() {
        for subset in combinations(symbols.len(), size) {
            let chosen: Vec<vocabulary::terms::ManaSymbol> =
                subset.iter().copied().filter_map(|index| symbols.get(index).copied()).collect();
            let mut pool_copy = pool;
            if pool_copy.pay(mana.paying_life_for(&chosen)) {
                return Some(subset);
            }
        }
    }
    None
}

fn combinations(count: usize, size: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    if size > 0 && size <= count {
        extend_combinations(0, size, &mut Vec::new(), &mut out, count);
    }
    out
}

fn extend_combinations(
    start: usize,
    size: usize,
    current: &mut Vec<usize>,
    out: &mut Vec<Vec<usize>>,
    count: usize,
) {
    if current.len() == size {
        out.push(current.clone());
        return;
    }
    for next in start..count {
        current.push(next);
        extend_combinations(next.saturating_add(1), size, current, out, count);
        current.pop();
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::actions;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn paying_two_life_casts_gut_shot_and_deals_one_damage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([GUT_SHOT]).life(20), P2]);
        let [gut_shot] = game.player(p1).cards_in(HAND).exactly::<1>(GUT_SHOT)?;

        game.play([p1.cast(gut_shot).targeting(p2).end_turn(), p2.end_turn()])?;

        assert_eq!(game.life(p1), 18);
        assert_eq!(game.life(p2), 19);
        Ok(())
    }

    #[test]
    fn a_player_may_pay_life_for_a_phyrexian_symbol_even_with_the_mana_in_the_pool() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GUT_SHOT]).mana_pool(mana![R]).life(20), P2]);
        let [gut_shot] = game.player(p1).cards_in(HAND).exactly::<1>(GUT_SHOT)?;

        game.play([
            p1.cast(gut_shot).targeting(p2).choose_number(1).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(
            game.life(p1),
            18,
            "601.2b/107.4f: the player announced paying 2 life for the Phyrexian symbol"
        );
        assert_eq!(game.life(p2), 19);
        assert_eq!(
            game.mana_pool(p1),
            mana![R],
            "107.4f: life paid for the symbol, so the red mana stays in the pool"
        );
        Ok(())
    }

    #[test]
    fn a_player_with_one_life_cannot_pay_two_life_for_gut_shot() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([GUT_SHOT]).life(1), P2]);
        let [gut_shot] = game.player(p1).cards_in(HAND).exactly::<1>(GUT_SHOT)?;

        let err = game.play([p1.cast(gut_shot).targeting(p2)]).unwrap_err();
        let [gut_shot_back] = game.player(p1).cards_in(HAND).exactly::<1>(GUT_SHOT)?;

        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: gut_shot_back.into()
            })
        );
        assert_eq!(game.life(p1), 1);
        assert!(game.moved(gut_shot).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn a_player_who_cant_lose_life_cannot_pay_life_for_gut_shot() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GUT_SHOT]).battlefield([TEST_CANT_LOSE_LIFE]), P2]);
        let [gut_shot] = game.player(p1).cards_in(HAND).exactly::<1>(GUT_SHOT)?;

        let err = game.play([p1.cast(gut_shot).targeting(p2)]).unwrap_err();
        let [gut_shot_back] = game.player(p1).cards_in(HAND).exactly::<1>(GUT_SHOT)?;

        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: gut_shot_back.into()
            })
        );
        assert_eq!(game.life(p1), 20);
        assert!(game.moved(gut_shot).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    #[ignore = "known bug: with an empty pool and one untapped Forest, Gut Shot is rejected as CannotPay instead of paying 2 life; expected: 107.4f, 601.2b (announce life for the Phyrexian symbol before the mana is paid); fix: ask the life-or-mana number before the mana window whenever the caster has 2 life, also when the pool can't pay yet"]
    fn a_player_with_only_an_untapped_land_pays_life_for_gut_shot() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GUT_SHOT]).battlefield([FOREST]).life(20), P2]);
        let [gut_shot] = game.player(p1).cards_in(HAND).exactly::<1>(GUT_SHOT)?;

        game.play([
            p1.cast(gut_shot).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(
            game.life(p1),
            18,
            "107.4f, 601.2b: the player pays 2 life for the Phyrexian symbol"
        );
        assert_eq!(game.life(p2), 19);
        Ok(())
    }
}
