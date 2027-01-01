use magic_engine::prelude::*;
use verdigris_plugin::Waiting;

/// 704.5j If two or more legendary permanents with the same name are controlled by the same
/// player, that player chooses one of them, and the rest are put into their owners’ graveyards.
///
/// This is called the “legend rule.”
///
/// # Notes
///
/// Grouping is by the first card of each group (`group_by`, which groups all the cards by
/// the comparison, not only neighbours): a card joins the first group
/// whose first card has the same name (201.2a) and the same controller. Names in common are
/// not transitive (201.2a: objects “have the same name if they have at least one name in
/// common, even if one or more of those objects have additional names”), so A, A//B, B do
/// not all land in one group under this rule: A//B joins A’s group, and B starts a group of
/// its own even though B shares a name with A//B, the group’s second card. 201.2a says when
/// two objects have the same name; it does not partition three or more into groups, so that
/// case is left as this grouping gives it.
pub fn r704_5j_legend_rule(game: &Game) -> Result<Outcome, Waiting> {
    let copies = game
        .all(permanent() & LEGENDARY)
        .group_by(|a, b| a.name() == b.name() && a.controller() == b.controller());
    let kept = game.ask(&CONTROLLER.choose(1, &copies))?;
    let rest = copies.except(&kept);
    Ok(put(rest).into(GRAVEYARD.of(OWNER)))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bevy::prelude::Entity;

    use verdigris_rule_engine::actions;
    use verdigris_rule_engine::mana;
    use verdigris_rule_engine::plugins;
    use verdigris_rule_engine::testing::*;
    use verdigris_rule_engine::{BATTLEFIELD, GRAVEYARD, HAND, LEGEND};

    #[test]
    fn legend_rule_keeps_the_chosen_permanent_and_buries_the_other() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA]),
            P2,
        ]);
        let [isamaru_1, isamaru_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;

        game.play([p1.pass_priority()])?;
        game.play([p1.keep_legendary(isamaru_1)])?;

        assert!(game.card(isamaru_1).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(isamaru_2).to(GRAVEYARD).of(p1));
        assert!(game.pending_choice().is_none());
        Ok(())
    }

    #[test]
    fn two_players_choosing_legends_at_the_same_time_each_keep_the_chosen_one() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA]),
            P2.battlefield([ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA]),
        ]);
        let [p1_keep, p1_bury] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;
        let [p2_keep, p2_bury] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;

        game.play([p1.pass_priority()])?;
        for _ in 0..4 {
            let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
                break;
            };
            if choice.id != LEGEND {
                break;
            }
            if *choice.player == Entity::from(p1) {
                game.play([p1.keep_legendary(p1_keep)])?;
            } else {
                game.play([p2.keep_legendary(p2_keep)])?;
            }
        }

        assert!(game.card(p1_keep).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(p1_bury).to(GRAVEYARD).of(p1));
        assert!(game.card(p2_keep).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(p2_bury).to(GRAVEYARD).of(p2));
        assert!(game.pending_choice().is_none());
        Ok(())
    }

    #[test]
    fn one_player_with_two_pairs_of_legends_is_asked_once_for_each_pair() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([
                ISAMARU_HOUND_OF_KONDA,
                ISAMARU_HOUND_OF_KONDA,
                ROGRAKH_SON_OF_ROHGAHH,
                ROGRAKH_SON_OF_ROHGAHH,
            ]),
            P2,
        ]);
        let [isamaru_keep, isamaru_bury] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;
        let [rograkh_keep, rograkh_bury] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ROGRAKH_SON_OF_ROHGAHH)?;

        game.play([p1.pass_priority()])?;
        let mut asked: Vec<BTreeSet<Entity>> = Vec::new();
        let mut asked_labels: Vec<&str> = Vec::new();
        for _ in 0..6 {
            let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
                break;
            };
            if choice.id != LEGEND {
                break;
            }
            let Some(among) = choice.fixed() else { break };
            asked.push(among.iter().copied().collect());
            asked_labels.push(if among.contains(&Entity::from(isamaru_keep)) {
                "isamaru"
            } else if among.contains(&Entity::from(rograkh_keep)) {
                "rograkh"
            } else {
                "other"
            });
            if among.contains(&Entity::from(isamaru_keep)) {
                game.play([p1.keep_legendary(isamaru_keep)])?;
            } else if among.contains(&Entity::from(rograkh_keep)) {
                game.play([p1.keep_legendary(rograkh_keep)])?;
            } else {
                break;
            }
        }

        assert_eq!(
            asked.len(),
            2,
            "each pair of legends is asked about once: {asked_labels:?}"
        );
        assert_ne!(asked[0], asked[1]);
        assert!(asked.contains(&BTreeSet::from([
            Entity::from(isamaru_keep),
            Entity::from(isamaru_bury)
        ])));
        assert!(asked.contains(&BTreeSet::from([
            Entity::from(rograkh_keep),
            Entity::from(rograkh_bury)
        ])));
        assert!(game.card(isamaru_keep).is_in(BATTLEFIELD).of(p1));
        assert!(game.card(rograkh_keep).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(isamaru_bury).to(GRAVEYARD).of(p1));
        assert!(game.moved(rograkh_bury).to(GRAVEYARD).of(p1));
        let [isamaru_buried] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ISAMARU_HOUND_OF_KONDA)?;
        let [rograkh_buried] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ROGRAKH_SON_OF_ROHGAHH)?;
        game.play([p1.arrange_graveyard([isamaru_buried, rograkh_buried])])?;
        assert!(game.pending_choice().is_none());
        Ok(())
    }

    #[test]
    fn a_face_down_legendary_permanent_has_no_name_and_is_not_legendary() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ISAMARU_HOUND_OF_KONDA])
                .hand([ISAMARU_HOUND_OF_KONDA, CYBER_CONVERSION])
                .mana_pool(mana![W, U, U]),
            P2,
        ]);
        let [isamaru_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ISAMARU_HOUND_OF_KONDA)?;
        let [isamaru_in_hand] =
            game.player(p1).cards_in(HAND).exactly::<1>(ISAMARU_HOUND_OF_KONDA)?;
        let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        let face_down_isamaru = *isamaru_on_battlefield;
        game.play([
            p1.cast(conversion).targeting(face_down_isamaru).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(*isamaru_in_hand).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.card(isamaru_on_battlefield).is_in(BATTLEFIELD).of(p1),
            "708.2a: no name, no legend rule"
        );
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 2);
        assert_eq!(
            game.player(p1).cards_in(GRAVEYARD).matching(ISAMARU_HOUND_OF_KONDA).len(),
            0
        );
        assert!(game.pending_choice().is_none());
        Ok(())
    }

    #[test]
    fn a_cant_be_destroyed_effect_does_not_save_the_other_legend() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([
                ISAMARU_HOUND_OF_KONDA,
                ISAMARU_HOUND_OF_KONDA,
                TEST_SAFE_HAVEN,
            ]),
            P2,
        ]);
        let [isamaru_1, isamaru_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;

        game.play([p1.pass_priority()])?;
        game.play([p1.keep_legendary(isamaru_1)])?;

        assert!(game.card(isamaru_1).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(isamaru_2).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn legend_rule_keeps_the_chosen_permanent_from_wasm() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "704.5j",
                &wasm_guest_bytes("magic_rules_wasm").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, ..]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.battlefield([ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA]),
            P2,
        ]);
        let [isamaru_1, isamaru_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;
        game.play([p1.pass_priority()])?;
        game.play([p1.keep_legendary(isamaru_1)])?;
        assert_eq!(
            game.plugin_error(),
            None,
            "704.5j must load as a WASM replacement"
        );
        assert!(game.card(isamaru_1).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(isamaru_2).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
