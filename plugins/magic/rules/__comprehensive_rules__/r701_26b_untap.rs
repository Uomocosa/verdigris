use magic_engine::prelude::*;

/// 701.26b To untap a permanent, rotate it back to the upright position from a sideways position.
/// Only tapped permanents can be untapped.
///
/// # Notes
///
/// Untap as a cost (`{Q}`) does not go through this rule today: paying an untap cost is still
/// an untap, so a “whenever … becomes untapped” trigger does not fire for those costs.
#[must_use]
pub fn r701_26b_untap(untap: Untap) -> Outcome {
    Outcome {
        actions: vec![Action::becomes(untap.permanent, Tapped::ID, false)],
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::BATTLEFIELD;
    use verdigris_rule_engine::plugins;
    use verdigris_rule_engine::testing::*;
    use verdigris_rule_engine::turns;

    #[test]
    fn a_permanent_that_skips_untap_stays_tapped() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1,
            P2.battlefield_tapped([GRIZZLY_BEARS, TEST_FROZEN_RELIC]),
        ]);
        let [relic] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_FROZEN_RELIC)?;
        let [p2_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;

        assert!(game.is_tapped(relic));
        assert!(!game.is_tapped(p2_bears));
        Ok(())
    }

    #[test]
    fn a_permanent_untaps_from_wasm() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "701.26b",
                &wasm_guest_bytes("magic_rules_wasm").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder()
            .plugins(&[wasm_plugin])
            .players([P1, P2.battlefield_tapped([GRIZZLY_BEARS])]);
        let [p2_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert_eq!(
            game.plugin_error(),
            None,
            "701.26b must load as a WASM replacement"
        );
        assert!(!game.is_tapped(p2_bears));
        Ok(())
    }
}
