use std::collections::BTreeMap;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{App, Entity};

use crate::COMMAND_ZONE;
use crate::GRAVEYARD;
use crate::LIBRARY;
use crate::cards;
use crate::players;
use crate::plugins;
use crate::rules;
use crate::testing;
use crate::turns;
use crate::zones;

pub struct GameBuilder {
    pub(crate) turn_number: u32,
    pub(crate) step: turns::Step,
    pub(crate) seed: u64,
    pub(crate) plugins: Vec<plugins::Plugin>,
}

impl Default for GameBuilder {
    fn default() -> Self {
        Self {
            turn_number: 1,
            step: turns::Step::PrecombatMain,
            seed: 0,
            plugins: Vec::new(),
        }
    }
}

impl GameBuilder {
    #[must_use]
    pub const fn seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    #[must_use]
    pub fn plugins(mut self, plugins: &[plugins::Plugin]) -> Self {
        self.plugins.extend_from_slice(plugins);
        self
    }

    #[must_use]
    pub const fn turn(mut self, number: u32, step: turns::Step) -> Self {
        self.turn_number = number;
        self.step = step;
        self
    }

    #[must_use]
    pub fn players<const N: usize>(
        self,
        players: [testing::PlayerSetup; N],
    ) -> (testing::MockGame, [testing::TestPlayer; N]) {
        let (mut game, entities) = self.spawn_game(&Vec::from(players));
        let spawned = {
            game.app.insert_resource(rules::GameRng::seeded(self.seed));
            std::array::from_fn(|index| {
                let seat = testing::PlayerSeat(index.saturating_add(1));
                let id =
                    entities.get(index).copied().unwrap_or(players::PlayerId(Entity::PLACEHOLDER));
                testing::TestPlayer::from_entity_and_seat(*id, seat)
            })
        };
        (game, spawned)
    }
}

#[atomic_delegates]
impl GameBuilder {
    pub(crate) fn spawn_game(
        &self,
        players: &[testing::PlayerSetup],
    ) -> (testing::MockGame, Vec<players::PlayerId>) {
    }

    #[must_use]
    pub(crate) fn spawn_players(
        app: &mut App,
        players: &[testing::PlayerSetup],
    ) -> Vec<players::PlayerId> {
    }

    pub(crate) fn spawn_battlefield(
        app: &mut App,
        player: players::PlayerId,
        setup: &testing::PlayerSetup,
        battlefield: Entity,
        entities: &[players::PlayerId],
    ) {
    }

    pub(crate) fn spawn_companion(
        app: &mut App,
        player: players::PlayerId,
        setup: &testing::PlayerSetup,
    ) {
    }

    pub(crate) fn spawn_command_zone(
        app: &mut App,
        player: players::PlayerId,
        setup: &testing::PlayerSetup,
        player_zones: &BTreeMap<zones::ZoneName, Entity>,
    ) {
    }

    #[must_use]
    pub(crate) fn is_legal_commander_pair(
        first: &cards::CardDefinition,
        second: &cards::CardDefinition,
    ) -> bool {
    }

    #[must_use]
    pub(crate) fn starting_deck(setup: &testing::PlayerSetup) -> Vec<cards::CardDefinition> {}

    #[must_use]
    pub(crate) fn deck_condition_matches(
        condition: &magic_vocabulary::logic::Condition,
        subject: Option<&cards::CardDefinition>,
        deck: &[cards::CardDefinition],
    ) -> bool {
    }

    pub(crate) fn spawn_tapped_battlefield(
        app: &mut App,
        player: players::PlayerId,
        setup: &testing::PlayerSetup,
        battlefield: Entity,
    ) {
    }
}

impl GameBuilder {
    #[must_use]
    pub(crate) fn condition_matches(
        condition: &magic_vocabulary::logic::Condition,
        definition: &cards::CardDefinition,
    ) -> bool {
        match condition {
            magic_vocabulary::logic::Condition::True => true,
            magic_vocabulary::logic::Condition::All(children) => {
                children.iter().all(|child| Self::condition_matches(child, definition))
            }
            magic_vocabulary::logic::Condition::Any(children) => {
                children.iter().any(|child| Self::condition_matches(child, definition))
            }
            magic_vocabulary::logic::Condition::Not(child) => {
                !Self::condition_matches(child, definition)
            }
            magic_vocabulary::logic::Condition::CardType(card_type) => {
                definition.front().type_line.types.contains(card_type)
            }
            magic_vocabulary::logic::Condition::Supertype(supertype) => {
                definition.front().type_line.supertypes.contains(supertype)
            }
            magic_vocabulary::logic::Condition::Subtype(subtype) => {
                definition.front().type_line.subtypes.contains(subtype)
            }
            magic_vocabulary::logic::Condition::NameIs(name) => definition.names().contains(&name),
            magic_vocabulary::logic::Condition::HasKeyword(id) => {
                definition.keywords().any(|keyword| keyword.id == *id)
            }
            magic_vocabulary::logic::Condition::Has(component) => {
                *component
                    == magic_vocabulary::logic::ComponentRef::of::<
                        magic_vocabulary::logic::CardDefinition,
                    >()
            }
            magic_vocabulary::logic::Condition::Color(color) => definition.colors().contains(color),
            _ => false,
        }
    }

    pub(crate) fn spawn_exile(
        app: &mut App,
        player: players::PlayerId,
        setup: &testing::PlayerSetup,
        exile: Entity,
    ) {
        for definition in setup.exile.iter().flatten().cloned() {
            let _ = app.world_mut().spawn((definition, zones::InZone(exile), cards::Owner(player)));
        }
    }

    pub(crate) fn spawn_library(
        app: &mut App,
        player: players::PlayerId,
        setup: &testing::PlayerSetup,
        player_zones: &BTreeMap<zones::ZoneName, Entity>,
    ) {
        let library = player_zones.get(&*LIBRARY).copied().unwrap_or(Entity::PLACEHOLDER);
        let library_cards = Self::starting_deck(setup);
        for definition in library_cards {
            let _ =
                app.world_mut().spawn((definition, zones::InZone(library), cards::Owner(player)));
        }
    }

    pub(crate) fn spawn_attraction_deck(
        app: &mut App,
        player: players::PlayerId,
        setup: &testing::PlayerSetup,
        player_zones: &BTreeMap<zones::ZoneName, Entity>,
    ) {
        let command = player_zones.get(&*COMMAND_ZONE).copied().unwrap_or(Entity::PLACEHOLDER);
        for definition in setup.attraction_deck.iter().cloned() {
            let _ =
                app.world_mut().spawn((definition, zones::InZone(command), cards::Owner(player)));
        }
    }

    pub(crate) fn spawn_graveyard(
        app: &mut App,
        player: players::PlayerId,
        setup: &testing::PlayerSetup,
        player_zones: &BTreeMap<zones::ZoneName, Entity>,
    ) {
        let graveyard = player_zones.get(&*GRAVEYARD).copied().unwrap_or(Entity::PLACEHOLDER);
        for definition in setup.graveyard.iter().flatten().cloned() {
            let _ =
                app.world_mut().spawn((definition, zones::InZone(graveyard), cards::Owner(player)));
        }
    }
}

#[rustfmt::skip]
impl GameBuilder {
    pub(crate) fn starting_deck_fulfils(condition: &magic_vocabulary::logic::Condition, deck: &[cards::CardDefinition]) -> bool { Self::deck_condition_matches(condition, None, deck) }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use bevy::prelude::{App, Entity, With};

    use crate::cards;
    use crate::players;
    use crate::testing::*;
    use crate::turns;
    use crate::zones;

    use super::GameBuilder;

    #[test]
    fn test_usage() {
        let (game, [p1, ..]) =
            MockGame::builder().turn(3, turns::Step::PostcombatMain).players([P1, P2.life(7)]);

        assert_eq!(game.life(p1), 20);
        let turn = game.turn();
        assert_eq!(turn.number, 3);
        assert_eq!(turn.step, turns::Step::PostcombatMain);
    }

    #[test]
    fn tapped_battlefield_spawns_tapped_permanents() {
        let mut app = App::new();
        let player = players::PlayerId(app.world_mut().spawn_empty().id());
        let battlefield = app.world_mut().spawn_empty().id();
        let setup = P1.battlefield_tapped([GRIZZLY_BEARS]);

        GameBuilder::spawn_tapped_battlefield(&mut app, player, &setup, battlefield);

        let mut found = app
            .world_mut()
            .query_filtered::<(Entity, &cards::Owner, &zones::InZone), With<cards::Tapped>>();
        let found: Vec<(Entity, players::PlayerId, Entity)> = found
            .iter(app.world())
            .map(|(entity, owner, in_zone)| (entity, **owner, **in_zone))
            .collect();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1, player);
        assert_eq!(found[0].2, battlefield);
    }

    #[test]
    fn graveyard_spawns_cards_in_their_owners_graveyard() {
        let mut app = App::new();
        let player = players::PlayerId(app.world_mut().spawn_empty().id());
        let graveyard = app.world_mut().spawn_empty().id();
        let player_zones = BTreeMap::from([(zones::ZoneName::Graveyard, graveyard)]);
        let setup = P1.graveyard([DREG_MANGLER]);

        GameBuilder::spawn_graveyard(&mut app, player, &setup, &player_zones);

        let mut found = app
            .world_mut()
            .query_filtered::<(Entity, &cards::Owner, &zones::InZone), With<cards::CardDefinition>>(
            );
        let found: Vec<(Entity, players::PlayerId, Entity)> = found
            .iter(app.world())
            .map(|(entity, owner, in_zone)| (entity, **owner, **in_zone))
            .collect();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1, player);
        assert_eq!(found[0].2, graveyard);
    }
}
