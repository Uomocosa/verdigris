use magic_engine::prelude::*;

/// 701.26a To tap a permanent, turn it sideways from an upright position. Only untapped permanents
/// can be tapped.
///
/// # Notes
///
/// A `tap()` effect writes `Attempt<Tap>` and this rule runs in the resolution-actions
/// pipeline, not in a settle step between the instructions of a resolving spell or ability: a
/// later instruction that asks whether the permanent is tapped still sees it untapped. No card
/// in the pool does that yet.
///
/// Tapping as a cost (`{T}`) does not go through this rule today: a tap cost is taken directly
/// when the cost is picked or paid, with no `Did<Tap>` written, as for harmonize's tap in
/// 601.2h ("No cast-cost part is recorded for them, so payment never re-taps them") and the
/// `{T}`/`{Q}` activation costs in 602.2.
#[must_use]
pub fn r701_26a_tap(tap: Tap) -> Outcome {
    let permanent = tap.permanent;
    permanent.becomes(TAPPED)
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::BATTLEFIELD;
    use verdigris_rule_engine::HAND;
    use verdigris_rule_engine::mana;
    use verdigris_rule_engine::plugins;
    use verdigris_rule_engine::testing::*;
    use verdigris_rule_engine::turns;

    #[test]
    fn declaring_an_attacker_taps_it() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
        ])?;

        assert!(game.is_attacking(bears_1));
        assert!(game.is_tapped(bears_1));
        assert!(!game.is_tapped(bears_2));
        Ok(())
    }

    #[test]
    fn pressure_point_taps_the_target_creature_and_draws() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([PRESSURE_POINT]).mana_pool(mana![1, W]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [pressure_point] = game.player(p1).cards_in(HAND).exactly::<1>(PRESSURE_POINT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(pressure_point).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.is_tapped(bears));
        game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn declaring_an_attacker_taps_it_from_wasm() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "701.26a",
                &wasm_guest_bytes("magic_rules_wasm").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
        ])?;
        assert_eq!(
            game.plugin_error(),
            None,
            "701.26a must load as a WASM replacement"
        );
        assert!(game.is_attacking(bears_1));
        assert!(game.is_tapped(bears_1));
        assert!(!game.is_tapped(bears_2));
        Ok(())
    }
}
