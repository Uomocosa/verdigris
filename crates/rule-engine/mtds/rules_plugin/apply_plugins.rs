use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
use bevy::prelude::{App, Update};

use crate::Rule;
use crate::SettleEvents;
use crate::StateBasedActions;
use crate::TriggerStack;
use crate::plugins;

pub fn apply_plugins(
    app: &mut App,
    plugins: &[plugins::Plugin],
) -> Result<(), plugins::ApplyError> {
    let remove_rule =
        |app: &mut App, placement: plugins::RulePlacement| -> Result<usize, plugins::ApplyError> {
            let unknown = || plugins::ApplyError::UnknownRule(placement.id.to_owned());
            let mut removed_any = false;
            let mut total = 0_usize;
            for (set, schedule) in placement.places {
                let removed = match schedule {
                    plugins::RuleSchedule::Update => {
                        app.remove_systems_in_set(Update, Rule(set), RemoveSystemsOnly)
                    }
                    plugins::RuleSchedule::StateBasedActions => {
                        app.remove_systems_in_set(StateBasedActions, Rule(set), RemoveSystemsOnly)
                    }
                    plugins::RuleSchedule::SettleEvents => {
                        app.remove_systems_in_set(SettleEvents, Rule(set), RemoveSystemsOnly)
                    }
                    plugins::RuleSchedule::TriggerStack => {
                        app.remove_systems_in_set(TriggerStack, Rule(set), RemoveSystemsOnly)
                    }
                };
                match removed {
                    Ok(count) => {
                        total = total.saturating_add(count);
                        removed_any = removed_any || count > 0;
                    }
                    Err(_) => {
                        if !removed_any
                            && placement.places.first().is_some_and(|(first, _)| *first == *set)
                        {
                            return Err(unknown());
                        }
                    }
                }
            }
            Ok(total)
        };
    let mut collected = plugins::PluginRules::default();
    for plugin in plugins {
        plugin(&mut collected);
    }
    for change in collected.changes {
        match change {
            plugins::PluginChange::Replace { id, apply } => {
                let Some(placement) = plugins::RulePlacement::of(&id) else {
                    return Err(plugins::ApplyError::UnknownRule(id));
                };
                remove_rule(app, placement)?;
                apply(app);
            }
            plugins::PluginChange::WasmReplace { id, apply } => {
                let Some(placement) = plugins::RulePlacement::of(&id) else {
                    return Err(plugins::ApplyError::UnknownRule(id));
                };
                if placement.performed().is_none()
                    && placement.game_only_cause().is_none()
                    && placement.game_and_events().is_none()
                {
                    return Err(plugins::ApplyError::NotReplaceable(id));
                }
                remove_rule(app, placement)?;
                apply(app);
            }
            plugins::PluginChange::AddWithWasm { event, apply } => {
                if !plugins::RulePlacement::is_performed_event(&event) {
                    return Err(plugins::ApplyError::UnknownRule(event));
                }
                apply(app);
            }
            plugins::PluginChange::Add { apply } => {
                apply(app);
            }
            plugins::PluginChange::Remove { id } => {
                let Some(placement) = plugins::RulePlacement::of(&id) else {
                    return Err(plugins::ApplyError::UnknownRule(id));
                };
                remove_rule(app, placement)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Update};

    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::GameToBeDeleted;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::Rule;
    use crate::RulesPlugin;
    use crate::actions;
    use crate::events;
    use crate::mana;
    use crate::plugins;
    use crate::testing::*;
    use magic_vocabulary::logic::Outcome;
    use magic_vocabulary::prelude::{put, top};

    use super::apply_plugins;

    #[test]
    fn test_usage() {
        fn no_changes(_rules: &mut plugins::PluginRules) {}
        let mut app = App::new();
        app.add_plugins(RulesPlugin);
        apply_plugins(&mut app, &[no_changes]).unwrap();
        assert!(app.get_schedule(Update).is_some());
    }

    #[test]
    fn a_plugin_replaces_mill_with_exile() -> TestResult {
        fn mill_into_exile(mut events: plugins::Events) -> Outcome {
            events
                .resolve::<events::Mill>()
                .into_iter()
                .map(|mill| {
                    put(top(mill.amount).of(LIBRARY.of(mill.player))).into(EXILE.of(mill.player))
                })
                .collect()
        }
        fn exile_plugin(rules: &mut plugins::PluginRules) {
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
        fn mill_into_exile(mut events: plugins::Events) -> Outcome {
            events
                .resolve::<events::Mill>()
                .into_iter()
                .map(|mill| {
                    put(top(mill.amount).of(LIBRARY.of(mill.player))).into(EXILE.of(mill.player))
                })
                .collect()
        }
        fn exile_plugin(rules: &mut plugins::PluginRules) {
            rules.replace("701.17a", mill_into_exile);
        }
        fn mill_one_card(mut events: plugins::Events) -> Outcome {
            events
                .resolve::<events::Mill>()
                .into_iter()
                .map(|mill| put(top(1).of(LIBRARY.of(mill.player))).into(GRAVEYARD.of(mill.player)))
                .collect()
        }
        fn one_card_plugin(rules: &mut plugins::PluginRules) {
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
        fn plugin(rules: &mut plugins::PluginRules) {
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
        fn mill_rule(_events: plugins::Events) -> Outcome {
            Outcome::nothing()
        }
        fn plugin(rules: &mut plugins::PluginRules) {
            rules.replace("999.9", mill_rule);
        }
        let (game, [_p1, ..]) = MockGame::builder().plugins(&[plugin]).players([P1, P2]);
        assert_eq!(
            game.plugin_error,
            Some(plugins::ApplyError::UnknownRule(String::from("999.9")))
        );
        assert!(game.plugin_error.as_ref().unwrap().to_string().contains("999.9"));
    }

    #[test]
    fn the_replacement_takes_the_old_place_in_the_rule_set() {
        fn mill_into_exile(mut events: plugins::Events) -> Outcome {
            events
                .resolve::<events::Mill>()
                .into_iter()
                .map(|mill| {
                    put(top(mill.amount).of(LIBRARY.of(mill.player))).into(EXILE.of(mill.player))
                })
                .collect()
        }
        fn plugin(rules: &mut plugins::PluginRules) {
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
        fn draw_nothing(_events: plugins::Events) -> Outcome {
            Outcome::nothing()
        }
        fn plugin(rules: &mut plugins::PluginRules) {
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
        fn plugin(rules: &mut plugins::PluginRules) {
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
        fn settle_nothing(_events: plugins::Events) -> Outcome {
            Outcome::nothing()
        }
        fn plugin(rules: &mut plugins::PluginRules) {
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

    #[test]
    fn a_plugin_rule_taking_game_and_events_mills_unless_the_player_has_five_or_less_life()
    -> TestResult {
        fn mill_unless_low_life(game: GameToBeDeleted, mut events: plugins::Events) -> Outcome {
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
        fn plugin(rules: &mut plugins::PluginRules) {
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
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_mill_with_wasm(
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
                "701.17a",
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
            ]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("701.17a");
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
        fn wasm_looping_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_mill_with_wasm(
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                10_000,
                "test/loop-forever",
            );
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
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("701.17a");
        assert!(
            errors.iter().any(|error| error.contains("701.17a") && error.contains("fuel")),
            "errors: {errors:?}"
        );
        Ok(())
    }

    #[test]
    fn a_wasm_plugin_that_panics_is_reported_and_the_game_goes_on() -> TestResult {
        fn wasm_panicking_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_mill_with_wasm(
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
                "test/panic",
            );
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
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("701.17a");
        assert!(
            errors.iter().any(|error| error.contains("701.17a")),
            "errors: {errors:?}"
        );
        Ok(())
    }

    #[test]
    fn a_wasm_plugin_naming_a_player_the_host_never_issued_is_refused() -> TestResult {
        fn wasm_unknown_handle_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_mill_with_wasm(
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
                "test/unknown-handle",
            );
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
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("701.17a");
        assert!(
            errors.iter().any(|error| error.contains("701.17a") && error.contains("424242")),
            "errors: {errors:?}"
        );
        Ok(())
    }

    #[test]
    fn a_wasm_plugin_is_not_called_when_there_is_no_mill() -> TestResult {
        fn wasm_looping_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_mill_with_wasm(
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                10_000,
                "test/loop-forever",
            );
        }
        let (mut game, [p1, _p2]) =
            MockGame::builder().plugins(&[wasm_looping_plugin]).players([P1, P2]);
        game.play([p1.pass_priority()])?;
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("701.17a");
        assert_eq!(
            errors.len(),
            0,
            "no mill, so the guest was never called: {errors:?}"
        );
        Ok(())
    }

    #[test]
    fn a_wasm_plugin_that_asks_for_too_much_memory_is_refused() -> TestResult {
        fn wasm_greedy_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_mill_with_wasm(
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
                "test/too-much-memory",
            );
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
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("701.17a");
        assert!(
            errors.iter().any(|error| error.contains("701.17a")),
            "errors: {errors:?}"
        );
        Ok(())
    }

    #[test]
    fn an_added_house_rule_runs_with_the_state_based_checks() -> TestResult {
        fn house_rule(game: GameToBeDeleted) -> Outcome {
            game.players
                .still_in_the_game()
                .into_iter()
                .map(|player| {
                    player.lose_life(1).when(
                        i32::try_from(player.hand().len()).unwrap_or(i32::MAX) > player.life(),
                    )
                })
                .collect()
        }
        fn plugin(rules: &mut plugins::PluginRules) {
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

    #[test]
    fn a_generically_replaced_life_rule_still_writes_did_so_triggers_see_the_loss() -> TestResult {
        fn lose_life_natively(mut events: plugins::Events) -> Outcome {
            events
                .resolve::<events::LoseLife>()
                .iter()
                .map(|loss| loss.player.life().decrease(loss.amount))
                .collect()
        }
        fn plugin(rules: &mut plugins::PluginRules) {
            rules.replace("119.3", lose_life_natively);
        }
        let (mut game, [p1, p2]) = MockGame::builder()
            .plugins(&[plugin])
            .players([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).life(), 17);
        assert!(
            game.did_rows::<events::LoseLife>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Int(3)),
            "603.2: a trigger on losing life reads Did<LoseLife> from the replacement"
        );
        Ok(())
    }

    #[test]
    fn removing_the_layers_rule_removes_every_layers_run() {
        fn plugin(rules: &mut plugins::PluginRules) {
            rules.remove("613.1");
        }
        let mut app = App::new();
        app.add_plugins(RulesPlugin);
        apply_plugins(&mut app, &[plugin]).unwrap();
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("613.1/after-turn"), RemoveSystemsOnly),
            Ok(0)
        ));
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("613.1/after-turn-end"), RemoveSystemsOnly),
            Ok(0)
        ));
        assert!(matches!(
            app.remove_systems_in_set(crate::SettleEvents, Rule("613.1"), RemoveSystemsOnly),
            Ok(0)
        ));
    }

    #[test]
    fn removing_603_3d_removes_the_trigger_stack_rule() {
        fn plugin(rules: &mut plugins::PluginRules) {
            rules.remove("603.3d");
        }
        let mut app = App::new();
        app.add_plugins(RulesPlugin);
        apply_plugins(&mut app, &[plugin]).unwrap();
        assert!(matches!(
            app.remove_systems_in_set(crate::TriggerStack, Rule("603.3d"), RemoveSystemsOnly),
            Ok(0)
        ));
    }

    #[test]
    fn a_wasm_plugin_replaces_the_life_rule_and_still_writes_did() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "119.3",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder()
            .plugins(&[wasm_plugin])
            .players([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("119.3");
        assert_eq!(errors.len(), 0, "wasm errors: {errors:?}");
        assert_eq!(game.player(p2).life(), 17);
        assert!(
            game.did_rows::<events::LoseLife>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Int(3))
        );
        Ok(())
    }

    #[test]
    fn a_wasm_plugin_for_an_unknown_rule_is_refused_at_load() {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "999.9",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (game, [_p1, ..]) = MockGame::builder().plugins(&[wasm_plugin]).players([P1, P2]);
        assert_eq!(
            game.plugin_error,
            Some(plugins::ApplyError::UnknownRule(String::from("999.9")))
        );
    }

    #[test]
    fn a_wasm_plugin_for_a_rule_with_no_event_and_no_state_based_moment_is_refused_at_load() {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "119.5",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (game, [_p1, ..]) = MockGame::builder().plugins(&[wasm_plugin]).players([P1, P2]);
        assert_eq!(
            game.plugin_error,
            Some(plugins::ApplyError::NotReplaceable(String::from("119.5")))
        );
    }

    #[test]
    fn a_wasm_zero_toughness_rule_buries_the_disfigured_creature() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "704.5f",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.hand([DISFIGURE]).mana_pool(mana![B]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [disfigure] = game.player(p1).cards_in(HAND).exactly::<1>(DISFIGURE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(disfigure).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("704.5f");
        assert_eq!(errors.len(), 0, "wasm errors: {errors:?}");
        assert!(game.player(p2).cards_in(GRAVEYARD).has(GRIZZLY_BEARS));
        Ok(())
    }

    #[test]
    fn a_wasm_legend_rule_asks_then_buries_the_other() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "704.5j",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, ..]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.battlefield([ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA]),
            P2,
        ]);
        let [first, second] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;
        game.play([p1.pass_priority()])?;
        game.play([p1.keep_legendary(first)])?;
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("704.5j");
        assert_eq!(errors.len(), 0, "wasm errors: {errors:?}");
        assert!(game.card(first).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(second).to(GRAVEYARD).of(p1));
        assert!(game.app.world().resource::<actions::PendingChoice>().is_none());
        Ok(())
    }

    #[test]
    fn a_wasm_zero_life_rule_loses_the_game_at_zero_life() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "704.5a",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder()
            .plugins(&[wasm_plugin])
            .players([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2.life(3)]);
        assert_eq!(
            game.plugin_error, None,
            "704.5a must load as a WASM replacement"
        );
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("704.5a");
        assert_eq!(errors.len(), 0, "wasm errors: {errors:?}");
        assert!(game.has_lost(p2));
        Ok(())
    }

    #[test]
    fn a_wasm_world_rule_buries_both_world_permanents() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "704.5k",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, ..]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.battlefield([CONCORDANT_CROSSROADS, CONCORDANT_CROSSROADS]),
            P2,
        ]);
        assert_eq!(
            game.plugin_error, None,
            "704.5k must load as a WASM replacement"
        );
        let [first, second] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(CONCORDANT_CROSSROADS)?;
        game.play([p1.pass_priority()])?;
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("704.5k");
        assert_eq!(errors.len(), 0, "wasm errors: {errors:?}");
        assert!(game.moved(first).to(GRAVEYARD).of(p1));
        assert!(game.moved(second).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn a_wasm_defending_player_rule_asks_at_beginning_of_combat() -> TestResult {
        use crate::players;
        use crate::turns;

        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "507.1",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2, p3]) = MockGame::builder()
            .plugins(&[wasm_plugin])
            .turn(2, turns::Step::PrecombatMain)
            .players([P1, P2.active(), P3]);
        assert_eq!(
            game.plugin_error, None,
            "507.1 must load as a WASM replacement"
        );
        game.play([
            p2.pass_to(turns::Step::BeginningOfCombat),
            p1.pass_to(turns::Step::BeginningOfCombat),
            p3.pass_to(turns::Step::BeginningOfCombat),
        ])?;
        game.play([p2.choose_defending_player(p3)])?;
        game.play([p2.pass_priority(), p3.pass_priority(), p1.pass_priority()])?;
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("507.1");
        assert_eq!(errors.len(), 0, "wasm errors: {errors:?}");
        assert!(game.has::<players::DefendingPlayer>(p3));
        Ok(())
    }

    #[test]
    fn a_wasm_mill_rule_that_asks_is_called_again_with_the_answer() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_mill_with_wasm(
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
                "test/mill-asking",
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([GRIZZLY_BEARS, WALKING_CORPSE])
                .battlefield([GRIZZLY_BEARS, WALKING_CORPSE]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [_corpse] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p2.choose([bears])])?;
        game.pass_priority()?;
        game.pass_priority()?;
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("701.17a");
        assert_eq!(errors.len(), 0, "wasm errors: {errors:?}");
        assert!(
            game.moved(bears).to(EXILE).of(p2),
            "the chosen permanent is exiled"
        );
        Ok(())
    }

    #[test]
    fn a_wasm_mill_rule_that_asks_twice_applies_once_after_both_answers() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_mill_with_wasm(
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
                "test/mill-asking-twice",
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([GRIZZLY_BEARS, WALKING_CORPSE]).battlefield([
                GRIZZLY_BEARS,
                WALKING_CORPSE,
                WATCHWOLF,
            ]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [corpse] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.card(bears).is_in(BATTLEFIELD).of(p2),
            "nothing is exiled before the first answer"
        );
        game.play([p2.choose([bears])])?;
        game.tick();
        assert!(
            game.card(bears).is_in(BATTLEFIELD).of(p2),
            "the first answer alone applies nothing: the rule asks again"
        );
        game.play([p2.choose([corpse])])?;
        for _ in 0..3 {
            game.tick();
        }
        assert!(
            game.moved(bears).to(EXILE).of(p2),
            "the first pick is exiled"
        );
        assert!(
            game.moved(corpse).to(EXILE).of(p2),
            "the second pick is exiled"
        );
        Ok(())
    }

    #[test]
    fn a_wasm_life_rule_that_asks_loses_life_only_after_the_answer() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_with_wasm(
                "119.3",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS, WALKING_CORPSE]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.player(p2).life(),
            20,
            "no life is lost before the answer"
        );
        game.play([p2.choose([bears])])?;
        game.tick();
        assert_eq!(
            game.player(p2).life(),
            17,
            "the loss happens after the answer"
        );
        assert!(
            game.moved(bears).to(EXILE).of(p2),
            "the chosen permanent is exiled"
        );
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("119.3");
        assert_eq!(errors.len(), 0, "wasm errors: {errors:?}");
        Ok(())
    }

    #[test]
    fn an_added_wasm_untap_rule_that_asks_exiles_only_after_the_answer() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.add_with_wasm(
                "untap",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder()
            .plugins(&[wasm_plugin])
            .players([P1.battlefield_tapped([GRIZZLY_BEARS, WALKING_CORPSE]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        for _ in 0..30 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority_all()?;
        }
        assert!(
            game.pending_choice().is_some(),
            "the untap rule asked at the untap step"
        );
        assert!(
            game.card(bears).is_in(BATTLEFIELD).of(p1),
            "nothing is exiled before the answer"
        );
        game.play([p1.choose([bears])])?;
        for _ in 0..5 {
            game.tick();
        }
        assert!(
            game.moved(bears).to(EXILE).of(p1),
            "the chosen permanent is exiled"
        );
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("added:untap");
        assert_eq!(errors.len(), 0, "wasm errors: {errors:?}");
        let _ = p2;
        Ok(())
    }

    #[test]
    fn a_wasm_mill_rule_whose_answerer_leaves_does_not_stop_the_game() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_mill_with_wasm(
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
                "test/mill-asking",
            );
        }
        let (mut game, [p1, p2, p3]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([GRIZZLY_BEARS, WALKING_CORPSE])
                .battlefield([GRIZZLY_BEARS, WALKING_CORPSE]),
            P3,
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.pending_choice().is_some(),
            "the mill choice is pending"
        );
        game.play([p2.concede()])?;
        for _ in 0..300 {
            if game.turn().number > 1 {
                break;
            }
            if game.priority().holder.is_some() {
                game.pass_priority_all()?;
            } else {
                game.tick();
            }
        }
        assert_eq!(
            game.turn().number,
            2,
            "800.4a: the game goes on after the answering player leaves"
        );
        let _ = p3;
        Ok(())
    }

    #[test]
    #[ignore = "known bug: a performed-event WASM rule that asks does not hold the resolving spell on the stack: 608.2n puts it into the graveyard while the guest's question is still pending, so instructions after the mill in the same spell also run before the answer; expected: the spell stays until the guest's outcome after the answer is carried (608.2c follows instructions in order, 608.2n is the final part, 608.2p after all steps); fix: hold the stack object in the resolution pipeline while a performed-event guest question it caused is unanswered, as r608_2d holds a held choose (native resolution change, outside this job)"]
    fn a_wasm_mill_rule_that_asks_keeps_the_spell_on_the_stack_until_the_answer() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_mill_with_wasm(
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
                "test/mill-asking",
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([GRIZZLY_BEARS, WALKING_CORPSE])
                .battlefield([GRIZZLY_BEARS, WALKING_CORPSE]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.pending_choice().is_some(),
            "the mill choice is pending while the spell resolves"
        );
        assert_eq!(
            game.stack().count(),
            1,
            "608.2n: the spell leaves the stack only as the final part of its resolution, after the answer"
        );
        game.play([p2.choose([bears])])?;
        assert!(
            game.moved(bears).to(EXILE).of(p2),
            "the chosen permanent is exiled after the answer"
        );
        Ok(())
    }

    #[test]
    fn an_added_wasm_rule_runs_beside_the_native_one_on_its_event() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.add_with_wasm(
                "life",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder()
            .plugins(&[wasm_plugin])
            .players([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("added:life");
        assert_eq!(errors.len(), 0, "wasm errors: {errors:?}");
        assert_eq!(
            game.player(p2).life(),
            14,
            "native 119.3 loses 3 and the added WASM rule loses 3 more"
        );
        Ok(())
    }

    #[test]
    fn an_added_wasm_rule_for_an_unknown_event_is_refused_at_load() {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.add_with_wasm(
                "bogus",
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
            );
        }
        let (game, [_p1, ..]) = MockGame::builder().plugins(&[wasm_plugin]).players([P1, P2]);
        assert_eq!(
            game.plugin_error,
            Some(plugins::ApplyError::UnknownRule(String::from("bogus")))
        );
    }

    #[test]
    fn a_wasm_plugin_naming_an_unknown_event_is_refused_and_the_game_goes_on() -> TestResult {
        fn wasm_plugin(rules: &mut plugins::PluginRules) {
            rules.replace_mill_with_wasm(
                &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
                1_000_000,
                "test/bogus-event",
            );
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[wasm_plugin]).players([
            P1.hand([TOME_SCOUR]).mana_pool(mana![U]),
            P2.library([GRIZZLY_BEARS, WALKING_CORPSE]),
        ]);
        let [tome_scour] = game.player(p1).cards_in(HAND).exactly::<1>(TOME_SCOUR)?;
        game.play([
            p1.cast(tome_scour).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 2);
        let errors = game.app.world().resource::<plugins::WasmGuests>().errors_for("701.17a");
        assert!(
            errors.iter().any(|error| error.contains("unknown event")),
            "errors: {errors:?}"
        );
        Ok(())
    }
}
