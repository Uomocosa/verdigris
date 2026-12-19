use crate::HAND;
use bevy::prelude::{Commands, Entity, Has, MessageWriter, Query};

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
pub fn r119_4_r119_8_pay_life(
    mut rejected: MessageWriter<actions::Rejected>,
    mut life_lost: MessageWriter<Attempt<events::LoseLife>>,
    mut commands: Commands,
    cards: PayingSpell<'_, '_>,
    pools: Query<&cards::ManaPool>,
    lives: Query<&players::Life>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    for (spell, definition, controller, owner, stage, cast_from, payment_choices, has_token) in
        cards.iter()
    {
        if *stage != stack::CastingStage::AwaitingPayment {
            continue;
        }
        if definition.cost.phyrexian.is_none() {
            continue;
        }
        let Ok(pool) = pools.get(***controller) else {
            continue;
        };
        let mut affordable = *pool;
        if affordable.pay(definition.cost) {
            continue;
        }
        let Ok(life) = lives.get(***controller) else {
            continue;
        };
        let payment = events::LoseLife {
            player: **controller,
            amount: 2,
        };
        if **life < 2 || !rust::Evaluator::legal(&answers, &payment) {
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
        life_lost.write(Attempt(payment));
        commands.entity(spell).remove::<stack::CastingStage>().remove::<stack::UnpaidCost>();
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::actions;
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
}
