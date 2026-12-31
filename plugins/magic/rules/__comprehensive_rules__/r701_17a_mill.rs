use magic_engine::prelude::*;

/// 701.17a For a player to mill a number of cards, that player puts that many cards from the top
/// of their library into their graveyard.
///
/// # See also
///
/// 701.17b A player can’t mill a number of cards greater than the number of cards in their library.
/// If given the choice to do so, they can’t choose to take that action. If instructed to do so,
/// they mill as many as possible. Similarly, the player can’t pay a cost that includes milling a
/// number of cards greater than the number of cards in their library.
#[must_use]
pub fn r701_17a_mill(mill: Mill) -> Outcome {
    let player = mill.player;
    let cards = top(mill.amount).of(LIBRARY.of(player));
    put(cards).into(GRAVEYARD.of(player))
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::events;
    use verdigris_rule_engine::mana;
    use verdigris_rule_engine::plugins;
    use verdigris_rule_engine::testing::*;
    use verdigris_rule_engine::{GRAVEYARD, HAND, LIBRARY};

    #[test]
    fn tome_scour_mills_the_top_five_cards() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([
                GRIZZLY_BEARS,
                WALKING_CORPSE,
                WATCHWOLF,
                TYPHOID_RATS,
                WIND_DRAKE,
                FOREST,
            ]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        let [_bears] = game.player(p2).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        let [_corpse] = game.player(p2).cards_in(LIBRARY).exactly::<1>(WALKING_CORPSE)?;
        let [_wolf] = game.player(p2).cards_in(LIBRARY).exactly::<1>(WATCHWOLF)?;
        let [_rats] = game.player(p2).cards_in(LIBRARY).exactly::<1>(TYPHOID_RATS)?;
        let [_drake] = game.player(p2).cards_in(LIBRARY).exactly::<1>(WIND_DRAKE)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [bears_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let [corpse_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(WALKING_CORPSE)?;
        let [wolf_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(WATCHWOLF)?;
        let [rats_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(TYPHOID_RATS)?;
        let [drake_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(WIND_DRAKE)?;
        game.play([p2.arrange_graveyard([
            drake_buried,
            rats_buried,
            wolf_buried,
            corpse_buried,
            bears_buried,
        ])])?;

        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 5);
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 1);
        assert!(game.player(p2).cards_in(GRAVEYARD).has(GRIZZLY_BEARS));
        assert!(game.player(p2).cards_in(GRAVEYARD).has(WALKING_CORPSE));
        assert!(game.player(p2).cards_in(GRAVEYARD).has(WATCHWOLF));
        assert!(game.player(p2).cards_in(GRAVEYARD).has(TYPHOID_RATS));
        assert!(game.player(p2).cards_in(GRAVEYARD).has(WIND_DRAKE));
        assert!(game.player(p2).cards_in(LIBRARY).has(FOREST));
        assert!(
            game.did_rows::<events::Mill>().iter().any(|row| row.value == frogmyr::Value::Int(5))
        );
        Ok(())
    }

    #[test]
    fn tome_scour_mills_as_many_cards_as_possible_when_the_library_is_short() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([GRIZZLY_BEARS, FOREST]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        let [_bears] = game.player(p2).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        let [_forest] = game.player(p2).cards_in(LIBRARY).exactly::<1>(FOREST)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [bears_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(FOREST)?;
        game.play([p2.arrange_graveyard([forest_buried, bears_buried])])?;

        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 2);
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 0);
        assert!(game.player(p2).cards_in(GRAVEYARD).has(GRIZZLY_BEARS));
        assert!(game.player(p2).cards_in(GRAVEYARD).has(FOREST));
        Ok(())
    }

    #[test]
    fn a_milled_card_that_is_never_buried_stays_in_its_owners_library() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([TEST_NEVER_BURIED]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        let [never_buried] = game.player(p2).cards_in(LIBRARY).exactly::<1>(TEST_NEVER_BURIED)?;

        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.card(never_buried).is_in(LIBRARY).of(p2));
        assert!(!game.card(never_buried).is_in(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn tome_scour_mills_the_top_five_cards_from_wasm() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "701.17a",
                &wasm_guest_bytes("magic_rules_wasm").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([
                GRIZZLY_BEARS,
                WALKING_CORPSE,
                WATCHWOLF,
                TYPHOID_RATS,
                WIND_DRAKE,
                FOREST,
            ]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.plugin_error(),
            None,
            "701.17a must load as a WASM replacement"
        );
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 5);
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 1);
        assert!(game.player(p2).cards_in(LIBRARY).has(FOREST));
        Ok(())
    }
}
