use crate::events;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query};
use vocabulary::logic;

use crate::Did;
use crate::Resolve;
use crate::damage;
use crate::players;
use crate::rules;

/// 119.3. If an effect causes a player to gain life or lose life, that player’s life total is
/// adjusted accordingly.
///
/// # See also
///
/// 119.9. Some triggered abilities are written, “Whenever [a player] gains life, . . . .” Such
/// abilities are treated as though they are written, “Whenever a source causes [a player] to gain
/// life, . . . .” If a player gains 0 life, no life gain event has occurred, and these abilities
/// won’t trigger.
///
/// 119.10. Some replacement effects are written, “If [a player] would gain life, . . . .” Such
/// abilities are treated as though they are written, “If a source would cause [a player] to gain
/// life, . . . .” If a player gains 0 life, no life gain event would occur, and these effects won’t
/// apply.
///
/// # Notes
///
/// 119.10’s “If a player gains 0 life, no life gain event would occur, and these effects won’t
/// apply” is not implemented: the replacement pipeline applies changes to `Attempt<GainLife>`
/// regardless of the amount; no card yet expresses a zero-life-gain replacement.
///
/// A loss whose follow-up reads the total life lost carries that follow-up
/// (`LoseLife::then`, 702.101a extort's “you gain life equal to the total life lost this
/// way”); a follow-up that reads no amount from the loss runs as the next instruction,
/// as before. This system holds the carried one until the
/// losses are lost, then applies it once per loss this way with their total on its
/// context, so the gain is announced with the amount really lost and a replacement on
/// the gain (614.1a) sees that amount. A replacement that replaces the loss itself
/// (“instead”) performs its own effects without the held follow-up, so life lost that way
/// does not count toward the gain; no card in the pool replaces a life loss with another
/// life loss. The follow-up is applied in the actions pipeline, after the resolving
/// object has left the stack, so its gain is announced a frame after the losses; the
/// same lag as the other held follow-ups (701.13a, 701.20a).
///
/// A follow-up chained after “gain the life lost” is skipped when nobody loses life:
/// `perform_life_changes` writes `Did<LoseLife>` only for a loss above 0, so
/// `apply_followed_losses` never sees a loss to carry its follow-up on. Gaining 0 life
/// would not be an event anyway (119.9 above), so this only bites a later chained
/// instruction that was meant to run regardless of the loss.
pub fn r119_3_life_loss() -> ScheduleConfigs<ScheduleSystem> {
    (perform_life_changes, apply_followed_losses).chain()
}

fn perform_life_changes(
    mut life_lost: MessageReader<Resolve<events::LoseLife>>,
    mut life_gained: MessageReader<Resolve<events::GainLife>>,
    mut lives: Query<&mut players::Life>,
    mut did_losses: MessageWriter<Did<events::LoseLife>>,
    mut triggers: MessageWriter<Did<events::GainLife>>,
) {
    for event in life_lost.read() {
        if let Ok(mut life) = lives.get_mut(*event.player) {
            *life =
                players::Life((**life).saturating_sub(damage::Damage::signed_amount(event.amount)));
            if event.amount > 0 {
                did_losses.write(Did((**event).clone()));
            }
        }
    }
    for event in life_gained.read() {
        if let Ok(mut life) = lives.get_mut(*event.player) {
            *life =
                players::Life((**life).saturating_add(damage::Damage::signed_amount(event.amount)));
            if event.amount > 0 {
                triggers.write(Did(**event));
            }
        }
    }
}

fn apply_followed_losses(
    mut losses: MessageReader<Did<events::LoseLife>>,
    mut commands: Commands,
    answers: rules::Rules,
) {
    let mut followed_losses: Vec<HeldFollowUp> = Vec::new();
    for loss in losses.read() {
        let Some(then) = &loss.then else {
            continue;
        };
        let held = followed_losses.iter_mut().find(|held| held.is_same_loss(loss));
        match held {
            Some(held) => held.lost = held.lost.saturating_add(loss.amount),
            None => followed_losses.push(HeldFollowUp {
                spell: loss.spell,
                source: loss.source,
                controller: loss.controller,
                cause: loss.cause,
                then: (**then).clone(),
                lost: loss.amount,
            }),
        }
    }
    for held in followed_losses {
        let event = events::AbilityContext {
            spell_or_ability: held.spell,
        };
        let mut context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
        context.source = held.source;
        context.controller = held.controller;
        context.cause = held.cause;
        let mut context = context.with_created(Vec::new());
        context.life_lost_by_previous_effect = held.lost;
        bevy::log::trace!(
            target: "verdigris::119.3",
            source = ?held.source,
            lost = held.lost,
            "applying the follow-up after the losses it followed are lost"
        );
        rules::EffectPerformer.perform_and_write(&held.then, &context, &mut commands, &[]);
    }
}

struct HeldFollowUp {
    spell: Entity,
    source: Entity,
    controller: players::PlayerId,
    cause: rules::EventId,
    then: logic::Effect,
    lost: u32,
}

impl HeldFollowUp {
    fn is_same_loss(&self, loss: &events::LoseLife) -> bool {
        self.spell == loss.spell
            && self.source == loss.source
            && self.controller == loss.controller
            && self.cause == loss.cause
            && loss.then.as_deref().is_some_and(|then| &self.then == then)
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::counters;
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn zero_life_gain_does_not_put_a_counter_on_pridemate() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([AJANIS_PRIDEMATE]).hand([TEST_ZERO_LIFE_GAIN]).mana_pool(mana![W]),
            P2,
        ]);
        let [pridemate] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AJANIS_PRIDEMATE)?;
        let [zero] = game.player(p1).cards_in(HAND).exactly::<1>(TEST_ZERO_LIFE_GAIN)?;
        game.play([
            p1.cast(zero).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.life(p1), 20);
        assert!(
            game.get::<counters::Counters>(pridemate)
                .is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
        );
        Ok(())
    }

    #[test]
    fn sign_in_blood_makes_the_target_draw_two_cards_and_lose_two_life() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SIGN_IN_BLOOD]).mana_pool(mana![B, B]),
            P2.library([LIGHTNING_BOLT, MURDER]),
        ]);
        let [sign_in_blood] = game.player(p1).cards_in(HAND).exactly::<1>(SIGN_IN_BLOOD)?;
        game.play([
            p1.cast(sign_in_blood).targeting(p2).end_turn(),
            p2.end_turn(),
        ])?;

        assert_eq!(game.life(p2), 18);
        assert_eq!(game.life(p1), 20);
        assert!(
            game.did_rows::<events::LoseLife>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Int(2))
        );
        assert!(game.player(p2).cards_in(HAND).has(LIGHTNING_BOLT));
        assert!(game.player(p2).cards_in(HAND).has(MURDER));
        Ok(())
    }

    #[test]
    fn sign_in_blood_can_target_its_controller() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SIGN_IN_BLOOD]).library([LIGHTNING_BOLT, MURDER]).mana_pool(mana![B, B]),
            P2,
        ]);
        let [sign_in_blood] = game.player(p1).cards_in(HAND).exactly::<1>(SIGN_IN_BLOOD)?;
        game.play([
            p1.cast(sign_in_blood).targeting(p1).end_turn(),
            p2.end_turn(),
        ])?;

        assert_eq!(game.life(p1), 18);
        assert!(game.player(p1).cards_in(HAND).has(LIGHTNING_BOLT));
        assert!(game.player(p1).cards_in(HAND).has(MURDER));
        Ok(())
    }

    #[test]
    fn sign_in_blood_targeting_an_empty_library_loses_the_game_at_the_next_state_based_check()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SIGN_IN_BLOOD]).mana_pool(mana![B, B]),
            P2.empty_library(),
        ]);
        let [sign_in_blood] = game.player(p1).cards_in(HAND).exactly::<1>(SIGN_IN_BLOOD)?;
        game.play([
            p1.cast(sign_in_blood).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.has_lost(p2));
        Ok(())
    }

    #[test]
    fn bitterblossom_makes_its_controller_lose_a_life_and_create_a_faerie_rogue_at_upkeep()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(1, turns::Step::Untap)
            .players([P1.battlefield([BITTERBLOSSOM]), P2]);
        game.play([p1.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 19, "119.3: you lose 1 life");
        assert_eq!(game.life(p2), 20);
        let [_token] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FAERIE_ROGUE_TOKEN)?;
        Ok(())
    }
}
