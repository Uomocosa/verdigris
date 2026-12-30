use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
use bevy::prelude::{App, IntoScheduleConfigs as _, Update};

use crate::LEGEND;
use crate::Rule;
use crate::StateBasedActions;
use crate::rules;
use crate::sdk;

pub fn apply_plugins(app: &mut App, plugins: &[sdk::Plugin]) -> Result<(), sdk::ApplyError> {
    const KNOWN: &[(&str, bool, u8)] = &[
        ("121.1", true, 0),
        ("701.17a", true, 1),
        ("704.5j", false, 2),
    ];
    let mut collected = sdk::PluginRules::default();
    for plugin in plugins {
        plugin(&mut collected);
    }
    for change in &collected.changes {
        let id = match change {
            sdk::PluginChange::ReplaceEvents { id, .. }
            | sdk::PluginChange::ReplaceStateBased { id, .. }
            | sdk::PluginChange::Remove { id } => id,
        };
        let Some(&(known_id, in_update, kind)) =
            KNOWN.iter().find(|(known_id, ..)| *known_id == id.as_str())
        else {
            return Err(sdk::ApplyError::UnknownRule(id.clone()));
        };
        match (kind, change) {
            (1, sdk::PluginChange::ReplaceEvents { .. })
            | (2, sdk::PluginChange::ReplaceStateBased { .. })
            | (_, sdk::PluginChange::Remove { .. }) => {}
            (
                0,
                sdk::PluginChange::ReplaceEvents { .. }
                | sdk::PluginChange::ReplaceStateBased { .. },
            ) => {
                return Err(sdk::ApplyError::NotReplaceable(id.clone()));
            }
            (1, sdk::PluginChange::ReplaceStateBased { .. }) => {
                return Err(sdk::ApplyError::WrongKind {
                    id: id.clone(),
                    expected: "an event rule",
                    actual: "a state-based rule",
                });
            }
            _ => {
                return Err(sdk::ApplyError::WrongKind {
                    id: id.clone(),
                    expected: "a state-based rule",
                    actual: "an event rule",
                });
            }
        }
        let removed = if in_update {
            app.remove_systems_in_set(Update, Rule(known_id), RemoveSystemsOnly)
        } else {
            app.remove_systems_in_set(StateBasedActions, Rule(known_id), RemoveSystemsOnly)
        };
        removed.map_err(|_| sdk::ApplyError::UnknownRule(id.clone()))?;
        match change {
            sdk::PluginChange::ReplaceEvents { rule, .. } => {
                app.add_systems(
                    Update,
                    sdk::Adapter::events::<sdk::MillInstruction>(*rule).in_set(Rule(known_id)),
                );
            }
            sdk::PluginChange::ReplaceStateBased { rule, .. } => {
                app.add_systems(
                    StateBasedActions,
                    sdk::Adapter::state_based(*rule, LEGEND, rules::EventId("704.5j/legend-rule"))
                        .in_set(Rule(known_id)),
                );
            }
            sdk::PluginChange::Remove { .. } => {}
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
    use crate::HAND;
    use crate::LIBRARY;
    use crate::Rule;
    use crate::RulesPlugin;
    use crate::actions;
    use crate::events;
    use crate::mana;
    use crate::sdk;
    use crate::sdk::traits::cards::Cards;
    use crate::testing::*;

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
        fn mill_into_exile(game: &sdk::GameView, events: &sdk::Events) -> sdk::Outcome {
            events
                .resolve::<sdk::MillInstruction>()
                .into_iter()
                .map(|mill| {
                    game.library(mill.player).top(mill.amount).put_into(sdk::Destination::Exile)
                })
                .collect()
        }
        fn plugin(rules: &mut sdk::PluginRules) {
            rules.replace("701.17a", mill_into_exile);
        }
        let (mut game, [p1, p2]) = MockGame::builder().plugins(&[plugin]).players([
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
        fn mill_into_exile(game: &sdk::GameView, events: &sdk::Events) -> sdk::Outcome {
            events
                .resolve::<sdk::MillInstruction>()
                .into_iter()
                .map(|mill| {
                    game.library(mill.player).top(mill.amount).put_into(sdk::Destination::Exile)
                })
                .collect()
        }
        fn mill_one_card(game: &sdk::GameView, events: &sdk::Events) -> sdk::Outcome {
            events
                .resolve::<sdk::MillInstruction>()
                .into_iter()
                .map(|mill| game.library(mill.player).top(1).put_into(sdk::Destination::Graveyard))
                .collect()
        }
        fn exile_plugin(rules: &mut sdk::PluginRules) {
            rules.replace("701.17a", mill_into_exile);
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
        fn mill_rule(_game: &sdk::GameView, _events: &sdk::Events) -> sdk::Outcome {
            sdk::Outcome::nothing()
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
        fn mill_into_exile(game: &sdk::GameView, events: &sdk::Events) -> sdk::Outcome {
            events
                .resolve::<sdk::MillInstruction>()
                .into_iter()
                .map(|mill| {
                    game.library(mill.player).top(mill.amount).put_into(sdk::Destination::Exile)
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
}
