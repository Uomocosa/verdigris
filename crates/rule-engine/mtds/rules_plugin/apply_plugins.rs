use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
use bevy::prelude::{App, Update};

use crate::Rule;
use crate::SettleEvents;
use crate::StateBasedActions;
use crate::sdk;

pub fn apply_plugins(app: &mut App, plugins: &[sdk::Plugin]) -> Result<(), sdk::ApplyError> {
    let remove_rule =
        |app: &mut App, placement: sdk::RulePlacement| -> Result<usize, sdk::ApplyError> {
            let unknown = || sdk::ApplyError::UnknownRule(placement.id.to_owned());
            match placement.schedule {
                sdk::RuleSchedule::Update => app
                    .remove_systems_in_set(Update, Rule(placement.id), RemoveSystemsOnly)
                    .map_err(|_| unknown()),
                sdk::RuleSchedule::StateBasedActions => app
                    .remove_systems_in_set(StateBasedActions, Rule(placement.id), RemoveSystemsOnly)
                    .map_err(|_| unknown()),
                sdk::RuleSchedule::SettleEvents => app
                    .remove_systems_in_set(SettleEvents, Rule(placement.id), RemoveSystemsOnly)
                    .map_err(|_| unknown()),
            }
        };
    let mut collected = sdk::PluginRules::default();
    for plugin in plugins {
        plugin(&mut collected);
    }
    for change in collected.changes {
        match change {
            sdk::PluginChange::Replace { id, apply } => {
                let Some(placement) = sdk::RulePlacement::of(&id) else {
                    return Err(sdk::ApplyError::UnknownRule(id));
                };
                remove_rule(app, placement)?;
                apply(app);
            }
            sdk::PluginChange::Add { apply } => {
                apply(app);
            }
            sdk::PluginChange::Remove { id } => {
                let Some(placement) = sdk::RulePlacement::of(&id) else {
                    return Err(sdk::ApplyError::UnknownRule(id));
                };
                remove_rule(app, placement)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Update};

    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::Game;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::Rule;
    use crate::RulesPlugin;
    use crate::actions;
    use crate::events;
    use crate::mana;
    use crate::sdk;
    use crate::testing::*;
    use magic_vocabulary::logic::Outcome;
    use magic_vocabulary::prelude::{put, top};

    use super::apply_plugins;

    #[test]
    fn test_usage() {
        fn no_changes(_rules: &mut sdk::PluginRules) {}
        let mut app = App::new();
        app.add_plugins(RulesPlugin);
        apply_plugins(&mut app, &[no_changes]).unwrap();
        assert!(app.get_schedule(Update).is_some());
    }

    #[test]
    fn a_plugin_replaces_mill_with_exile() -> TestResult {
        fn mill_into_exile(mut events: sdk::Events) -> Outcome {
            events
                .resolve::<events::Mill>()
                .into_iter()
                .map(|mill| {
                    put(top(mill.amount).of(LIBRARY.of(mill.player))).into(EXILE.of(mill.player))
                })
                .collect()
        }
        fn exile_plugin(rules: &mut sdk::PluginRules) {
            rules.replace("701.17a", mill_into_exile);
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[exile_plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([
                GRIZZLY_BEARS,
                WALKING_CORPSE,
                WATCHWOLF,
                TYPHOID_RATS,
                WIND_DRAKE,
            ]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).cards_in(EXILE).count(), 5);
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 0);
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 0);
        assert!(
            game.did_rows::<events::Mill>().iter().any(|row| row.value == frogmyr::Value::Int(5))
        );
        Ok(())
    }

    #[test]
    fn the_last_plugin_that_names_mill_wins() -> TestResult {
        fn mill_into_exile(mut events: sdk::Events) -> Outcome {
            events
                .resolve::<events::Mill>()
                .into_iter()
                .map(|mill| {
                    put(top(mill.amount).of(LIBRARY.of(mill.player))).into(EXILE.of(mill.player))
                })
                .collect()
        }
        fn exile_plugin(rules: &mut sdk::PluginRules) {
            rules.replace("701.17a", mill_into_exile);
        }
        fn mill_one_card(mut events: sdk::Events) -> Outcome {
            events
                .resolve::<events::Mill>()
                .into_iter()
                .map(|mill| put(top(1).of(LIBRARY.of(mill.player))).into(GRAVEYARD.of(mill.player)))
                .collect()
        }
        fn one_card_plugin(rules: &mut sdk::PluginRules) {
            rules.replace("701.17a", mill_one_card);
        }
        let (mut game, [p1, p2]) =
            MockGame::builder().plugins(&[exile_plugin, one_card_plugin]).players([
                P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
                P2.library([GRIZZLY_BEARS, WALKING_CORPSE]),
            ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 1);
        assert_eq!(game.player(p2).cards_in(EXILE).count(), 0);
        assert!(
            game.did_rows::<events::Mill>().iter().any(|row| row.value == frogmyr::Value::Int(5))
        );
        Ok(())
    }

    #[test]
    fn a_plugin_removes_the_legend_rule() -> TestResult {
        fn plugin(rules: &mut sdk::PluginRules) {
            rules.remove("704.5j");
        }
        let (mut game, [p1, ..]) = MockGame::builder().plugins(&[plugin]).players([
            P1.battlefield([ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA]),
            P2,
        ]);
        let [first, second] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;
        game.play([p1.pass_priority()])?;
        assert!(game.card(first).is_in(BATTLEFIELD).of(p1));
        assert!(game.card(second).is_in(BATTLEFIELD).of(p1));
        assert!(game.app.world().resource::<actions::PendingChoice>().is_none());
        Ok(())
    }

    #[test]
    fn an_unknown_rule_number_is_an_error_naming_it() {
        fn mill_rule(_events: sdk::Events) -> Outcome {
            Outcome::nothing()
        }
        fn plugin(rules: &mut sdk::PluginRules) {
            rules.replace("999.9", mill_rule);
        }
        let (game, [_p1, ..]) = MockGame::builder().plugins(&[plugin]).players([P1, P2]);
        assert_eq!(
            game.plugin_error,
            Some(sdk::ApplyError::UnknownRule(String::from("999.9")))
        );
        assert!(game.plugin_error.as_ref().unwrap().to_string().contains("999.9"));
    }

    #[test]
    fn the_replacement_takes_the_old_place_in_the_rule_set() {
        fn mill_into_exile(mut events: sdk::Events) -> Outcome {
            events
                .resolve::<events::Mill>()
                .into_iter()
                .map(|mill| {
                    put(top(mill.amount).of(LIBRARY.of(mill.player))).into(EXILE.of(mill.player))
                })
                .collect()
        }
        fn plugin(rules: &mut sdk::PluginRules) {
            rules.replace("701.17a", mill_into_exile);
        }
        let mut app = App::new();
        app.add_plugins(RulesPlugin);
        apply_plugins(&mut app, &[plugin]).unwrap();
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("701.17a"), RemoveSystemsOnly),
            Ok(1)
        ));
    }

    #[test]
    fn any_known_rule_can_be_replaced_not_only_mill() {
        fn draw_nothing(_events: sdk::Events) -> Outcome {
            Outcome::nothing()
        }
        fn plugin(rules: &mut sdk::PluginRules) {
            rules.replace("121.1", draw_nothing);
        }
        let mut app = App::new();
        app.add_plugins(RulesPlugin);
        apply_plugins(&mut app, &[plugin]).unwrap();
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("121.1"), RemoveSystemsOnly),
            Ok(1)
        ));
    }

    #[test]
    fn a_plugin_can_remove_a_resolution_rule() -> TestResult {
        fn plugin(rules: &mut sdk::PluginRules) {
            rules.remove("119.3");
        }
        let (mut game, [p1, p2]) = MockGame::builder()
            .plugins(&[plugin])
            .players([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).life(), 20);
        Ok(())
    }

    #[test]
    fn the_replacement_takes_the_old_place_in_a_settle_rule_set() {
        fn settle_nothing(_events: sdk::Events) -> Outcome {
            Outcome::nothing()
        }
        fn plugin(rules: &mut sdk::PluginRules) {
            rules.replace("400.6", settle_nothing);
        }
        let mut app = App::new();
        app.add_plugins(RulesPlugin);
        apply_plugins(&mut app, &[plugin]).unwrap();
        assert!(matches!(
            app.remove_systems_in_set(crate::SettleEvents, Rule("400.6"), RemoveSystemsOnly),
            Ok(1)
        ));
    }

    const WASM_MILL: &[u8] =
        include_bytes!("../../tests/fixtures/wasm_mill_guest/mill_into_exile.wasm");

    #[test]
    fn a_plugin_rule_taking_game_and_events_mills_unless_the_player_has_five_or_less_life()
    -> TestResult {
        fn mill_unless_low_life(game: Game, mut events: sdk::Events) -> Outcome {
            events
                .resolve::<events::Mill>()
                .into_iter()
                .filter(|mill| game.players.view(mill.player).life() > 5)
                .map(|mill| {
                    put(top(mill.amount).of(LIBRARY.of(mill.player)))
                        .into(GRAVEYARD.of(mill.player))
                })
                .collect()
        }
        fn plugin(rules: &mut sdk::PluginRules) {
            rules.replace("701.17a", mill_unless_low_life);
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([
                GRIZZLY_BEARS,
                WALKING_CORPSE,
                WATCHWOLF,
                TYPHOID_RATS,
                WIND_DRAKE,
            ])
            .life(5),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 5);
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 0);
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([
                GRIZZLY_BEARS,
                WALKING_CORPSE,
                WATCHWOLF,
                TYPHOID_RATS,
                WIND_DRAKE,
            ])
            .life(6),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 5);
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 0);
        Ok(())
    }

    #[test]
    fn a_wasm_plugin_replaces_mill_with_exile() -> TestResult {
        fn wasm_plugin(rules: &mut sdk::PluginRules) {
            rules.replace_mill_with_wasm(WASM_MILL, 1_000_000, 0);
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([
                GRIZZLY_BEARS,
                WALKING_CORPSE,
                WATCHWOLF,
                TYPHOID_RATS,
                WIND_DRAKE,
            ]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        let errors = &game.app.world().resource::<sdk::WasmMill>().errors;
        assert_eq!(errors.len(), 0, "wasm errors: {errors:?}");
        assert_eq!(game.player(p2).cards_in(EXILE).count(), 5);
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 0);
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 0);
        assert!(
            game.did_rows::<events::Mill>().iter().any(|row| row.value == frogmyr::Value::Int(5))
        );
        Ok(())
    }

    #[test]
    fn a_wasm_plugin_that_never_ends_runs_out_of_fuel_and_the_game_goes_on() -> TestResult {
        fn wasm_looping_plugin(rules: &mut sdk::PluginRules) {
            rules.replace_mill_with_wasm(WASM_MILL, 10_000, 1);
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_looping_plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([
                GRIZZLY_BEARS,
                WALKING_CORPSE,
                WATCHWOLF,
                TYPHOID_RATS,
                WIND_DRAKE,
            ]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 5);
        assert_eq!(game.player(p2).cards_in(EXILE).count(), 0);
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 0);
        let errors = &game.app.world().resource::<sdk::WasmMill>().errors;
        assert!(
            errors.iter().any(|error| error.contains("701.17a") && error.contains("fuel")),
            "errors: {errors:?}"
        );
        Ok(())
    }

    #[test]
    fn a_wasm_plugin_that_panics_is_reported_and_the_game_goes_on() -> TestResult {
        fn wasm_panicking_plugin(rules: &mut sdk::PluginRules) {
            rules.replace_mill_with_wasm(WASM_MILL, 1_000_000, 2);
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_panicking_plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([
                GRIZZLY_BEARS,
                WALKING_CORPSE,
                WATCHWOLF,
                TYPHOID_RATS,
                WIND_DRAKE,
            ]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 5);
        assert_eq!(game.player(p2).cards_in(EXILE).count(), 0);
        let errors = &game.app.world().resource::<sdk::WasmMill>().errors;
        assert!(
            errors.iter().any(|error| error.contains("701.17a")),
            "errors: {errors:?}"
        );
        Ok(())
    }

    #[test]
    fn a_wasm_plugin_naming_a_player_the_host_never_issued_is_refused() -> TestResult {
        fn wasm_unknown_handle_plugin(rules: &mut sdk::PluginRules) {
            rules.replace_mill_with_wasm(WASM_MILL, 1_000_000, 3);
        }
        let (mut game, [p1, p2]) =
            MockGame::builder().plugins(&[wasm_unknown_handle_plugin]).players([
                P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
                P2.library([
                    GRIZZLY_BEARS,
                    WALKING_CORPSE,
                    WATCHWOLF,
                    TYPHOID_RATS,
                    WIND_DRAKE,
                ]),
            ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 5);
        assert_eq!(game.player(p2).cards_in(EXILE).count(), 0);
        let errors = &game.app.world().resource::<sdk::WasmMill>().errors;
        assert!(
            errors.iter().any(|error| error.contains("701.17a") && error.contains("424242")),
            "errors: {errors:?}"
        );
        Ok(())
    }

    #[test]
    fn a_wasm_plugin_is_not_called_when_there_is_no_mill() -> TestResult {
        fn wasm_looping_plugin(rules: &mut sdk::PluginRules) {
            rules.replace_mill_with_wasm(WASM_MILL, 10_000, 1);
        }
        let (mut game, [p1, _p2]) =
            MockGame::builder().plugins(&[wasm_looping_plugin]).players([P1, P2]);
        game.play([p1.pass_priority()])?;
        let errors = &game.app.world().resource::<sdk::WasmMill>().errors;
        assert_eq!(
            errors.len(),
            0,
            "no mill, so the guest was never called: {errors:?}"
        );
        Ok(())
    }

    #[test]
    fn a_wasm_plugin_that_asks_for_too_much_memory_is_refused() -> TestResult {
        fn wasm_greedy_plugin(rules: &mut sdk::PluginRules) {
            rules.replace_mill_with_wasm(WASM_MILL, 1_000_000, 4);
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_greedy_plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([
                GRIZZLY_BEARS,
                WALKING_CORPSE,
                WATCHWOLF,
                TYPHOID_RATS,
                WIND_DRAKE,
            ]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 5);
        assert_eq!(game.player(p2).cards_in(EXILE).count(), 0);
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 0);
        let errors = &game.app.world().resource::<sdk::WasmMill>().errors;
        assert!(
            errors.iter().any(|error| error.contains("701.17a")),
            "errors: {errors:?}"
        );
        Ok(())
    }

    #[test]
    fn an_added_house_rule_runs_with_the_state_based_checks() -> TestResult {
        fn house_rule(game: Game) -> Outcome {
            game.each_player(|player| {
                player
                    .lose_life(1)
                    .when(i32::try_from(player.hand().len()).unwrap_or(i32::MAX) > player.life())
            })
        }
        fn plugin(rules: &mut sdk::PluginRules) {
            rules.add(house_rule);
        }
        let (mut game, [p1, p2]) = MockGame::builder()
            .plugins(&[plugin])
            .players([P1.hand([GRIZZLY_BEARS, GRIZZLY_BEARS]).life(1), P2]);
        let _ = p2;
        game.play([p1.pass_priority()])?;
        game.play([p2.pass_priority()])?;
        assert!(
            game.has_lost(p1),
            "a made-up house rule: more cards in hand than life loses 1 life, repeatedly until 0"
        );
        Ok(())
    }
}
