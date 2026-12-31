use magic_engine::prelude::*;
use verdigris_plugin::Events;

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
/// A follow-up chained after a life loss (“you gain life equal to the total life lost this way”,
/// 702.101a) is applied by the engine part that carries out an effect’s follow-up, once per loss
/// this way with their total, after the losses are lost; this rule only adjusts the totals.
#[must_use]
pub fn r119_3_life_loss(events: &Events) -> Outcome {
    let lost: Outcome = events
        .resolve::<LoseLife>()
        .into_iter()
        .map(|loss| loss.player.life().decrease(loss.amount))
        .collect();
    let gained: Outcome = events
        .resolve::<GainLife>()
        .into_iter()
        .map(|gain| gain.player.life().increase(gain.amount))
        .collect();
    lost.plus(&gained)
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::counters;
    use verdigris_rule_engine::events;
    use verdigris_rule_engine::mana;
    use verdigris_rule_engine::plugins;
    use verdigris_rule_engine::testing::*;
    use verdigris_rule_engine::turns;
    use verdigris_rule_engine::{BATTLEFIELD, HAND};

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

    #[test]
    fn sign_in_blood_loses_two_life_from_wasm() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "119.3",
                &wasm_guest_bytes("magic_rules_wasm").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.hand([SIGN_IN_BLOOD]).mana_pool(mana![B, B]),
            P2.library([LIGHTNING_BOLT, MURDER]),
        ]);
        let [sign_in_blood] = game.player(p1).cards_in(HAND).exactly::<1>(SIGN_IN_BLOOD)?;
        game.play([
            p1.cast(sign_in_blood).targeting(p2).end_turn(),
            p2.end_turn(),
        ])?;
        assert_eq!(
            game.plugin_error(),
            None,
            "119.3 must load as a WASM replacement"
        );
        assert_eq!(game.life(p2), 18);
        assert_eq!(game.life(p1), 20);
        Ok(())
    }
}
