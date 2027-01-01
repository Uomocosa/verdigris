use magic_engine::prelude::*;

/// 704.5i If a planeswalker has loyalty 0, it’s put into its owner’s graveyard.
///
/// # See also
///
/// 306.9. If a planeswalker’s loyalty is 0, it’s put into its owner’s graveyard. (This is a
/// state-based action. See rule 704.)
///
/// 122.1e The number of loyalty counters on a planeswalker on the battlefield indicates how much
/// loyalty it has. A planeswalker with 0 loyalty is put into its owner’s graveyard as a
/// state-based action. See rule 704.
#[must_use]
pub fn r704_5i_zero_loyalty(game: &Game) -> Outcome {
    game.each(planeswalker())
        .with(|planeswalker| planeswalker.loyalty() == 0)
        .put_into(GRAVEYARD.of(OWNER))
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::mana;
    use verdigris_rule_engine::plugins;
    use verdigris_rule_engine::testing::*;
    use verdigris_rule_engine::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn a_planeswalker_with_zero_loyalty_goes_to_the_graveyard_from_wasm() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "704.5i",
                &wasm_guest_bytes("magic_rules_wasm").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.battlefield([SPACE_BELEREN]),
            P2.active().hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [beleren] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPACE_BELEREN)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p2.cast(bolt).targeting(beleren).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert_eq!(
            game.plugin_error(),
            None,
            "704.5i must load as a WASM replacement"
        );
        assert!(game.moved(beleren).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
