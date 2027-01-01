use magic_engine::prelude::*;

/// 704.5a If a player has 0 or less life, that player loses the game.
#[must_use]
pub fn r704_5a_zero_life(game: &Game) -> Outcome {
    game.each_player(|player| player.lose_the_game().when(player.life() <= 0))
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::mana;
    use verdigris_rule_engine::plugins;
    use verdigris_rule_engine::testing::*;
    use verdigris_rule_engine::{BATTLEFIELD, HAND};

    #[test]
    fn bolt_to_zero_life_loses_the_game() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2.life(3)]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.has_lost(p2));
        Ok(())
    }

    #[test]
    fn zero_life_does_not_lose_while_platinum_angel_is_on_the_battlefield() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([PLATINUM_ANGEL]).life(0),
            P2.hand([DOOM_BLADE]).mana_pool(mana![1, B]),
        ]);
        let [angel] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PLATINUM_ANGEL)?;
        let [doom_blade] = game.player(p2).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        game.pass_priority()?;
        assert!(!game.has_lost(p1));
        game.play([
            p2.cast(doom_blade).targeting(angel).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.has_lost(p1));
        Ok(())
    }

    #[test]
    fn a_waiting_trigger_goes_on_the_stack_while_a_player_at_zero_life_cant_lose() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([PLATINUM_ANGEL, SPORE_CRAWLER]).life(0),
            P2.hand([DOOM_BLADE]).mana_pool(mana![1, B]),
        ]);
        let [crawler] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPORE_CRAWLER)?;
        let [doom_blade] = game.player(p2).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        game.pass_priority()?;
        game.play([
            p2.cast(doom_blade).targeting(crawler).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(!game.has_lost(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn bolt_to_zero_life_loses_the_game_from_wasm() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "704.5a",
                &wasm_guest_bytes("magic_rules_wasm").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder()
            .plugins(&[wasm_plugin])
            .players([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2.life(3)]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.plugin_error(),
            None,
            "704.5a must load as a WASM replacement"
        );
        assert!(game.has_lost(p2));
        Ok(())
    }
}
