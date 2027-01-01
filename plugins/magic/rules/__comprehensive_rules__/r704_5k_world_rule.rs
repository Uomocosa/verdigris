use magic_engine::prelude::*;

/// 704.5k If two or more permanents have the supertype world, all except the one that has had the
/// world supertype for the shortest amount of time are put into their owners’ graveyards.
///
/// In the event of a tie for the shortest amount of time, all are put into their owners’
/// graveyards. This is called the “world rule.”
///
/// # See also
///
/// 205.4f Any permanent with the supertype “world” is subject to the state-based action for world
/// permanents, also called the “world rule” (see rule 704.5k).
///
/// # Notes
///
/// No effect grants or removes the world supertype, so the time a permanent has had the supertype
/// is the time it entered the battlefield. An effect that grants world later would need its own
/// timestamp.
///
/// 801.12. The “world rule” (see rule 704.5k) applies to a permanent only if other world permanents
/// are within its controller’s range of influence. The engine has no range of influence yet, so
/// this variant rule is not applied.
#[must_use]
pub fn r704_5k_world_rule(game: &Game) -> Outcome {
    let worlds = game.all(permanent() & WORLD);
    let newest = worlds.newest();
    let rest = worlds.except(&newest);
    put(rest).into(GRAVEYARD.of(OWNER))
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::mana;
    use verdigris_rule_engine::plugins;
    use verdigris_rule_engine::testing::*;
    use verdigris_rule_engine::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn two_world_permanents_entering_together_are_both_buried() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([CONCORDANT_CROSSROADS, CONCORDANT_CROSSROADS]),
            P2,
        ]);
        let [crossroads_1, crossroads_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(CONCORDANT_CROSSROADS)?;

        game.play([p1.pass_priority()])?;

        assert!(game.moved(crossroads_1).to(GRAVEYARD).of(p1));
        assert!(game.moved(crossroads_2).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn the_newer_world_permanent_survives_and_the_older_one_is_buried() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CONCORDANT_CROSSROADS])
                .hand([CONCORDANT_CROSSROADS])
                .mana_pool(mana![G]),
            P2,
        ]);
        let [crossroads_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CONCORDANT_CROSSROADS)?;
        let [crossroads_in_hand] =
            game.player(p1).cards_in(HAND).exactly::<1>(CONCORDANT_CROSSROADS)?;

        game.play([
            p1.cast(crossroads_in_hand).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(crossroads_on_battlefield).to(GRAVEYARD).of(p1));
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 1);
        Ok(())
    }

    #[test]
    fn a_lone_world_permanent_stays() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.battlefield([CONCORDANT_CROSSROADS]), P2]);
        let [crossroads] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CONCORDANT_CROSSROADS)?;
        game.play([p1.pass_priority()])?;
        assert!(game.card(crossroads).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn the_newer_world_permanent_survives_from_wasm() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "704.5k",
                &wasm_guest_bytes("magic_rules_wasm").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.battlefield([CONCORDANT_CROSSROADS])
                .hand([CONCORDANT_CROSSROADS])
                .mana_pool(mana![G]),
            P2,
        ]);
        let [crossroads_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CONCORDANT_CROSSROADS)?;
        let [crossroads_in_hand] =
            game.player(p1).cards_in(HAND).exactly::<1>(CONCORDANT_CROSSROADS)?;
        game.play([
            p1.cast(crossroads_in_hand).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.plugin_error(),
            None,
            "704.5k must load as a WASM replacement"
        );
        assert!(
            game.moved(crossroads_on_battlefield).to(GRAVEYARD).of(p1),
            "the filled Game carries when each world permanent got the supertype"
        );
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 1);
        Ok(())
    }
}
