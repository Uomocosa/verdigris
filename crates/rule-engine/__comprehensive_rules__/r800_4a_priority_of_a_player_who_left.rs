use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageWriter, Query, With};

use crate::Attempt;
use crate::Did;
use crate::EXILE;
use crate::FACE_DOWN_CONSPIRACY;
use crate::GameMut;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;

const CAUSE: rules::EventId = rules::EventId("800.4a/player-left");
const REVEAL_CAUSE: rules::EventId = rules::EventId("702.106e/reveal-conspiracy");

/// 800.4a When a player leaves the game, all objects (see rule 109) owned by that player leave the
/// game and any effects which give that player control of any objects or players end. Then, if that
/// player controlled any objects on the stack not represented by cards, those objects cease to
/// exist. Then, if there are any objects still controlled by that player, those objects are exiled.
/// This is not a state-based action. It happens as soon as the player leaves the game. If the
/// player who left the game had priority at the time they left, priority passes to the next player
/// in turn order who’s still in the game.
///
/// # See also
///
/// 702.106e If a player leaves the game, all face-down conspiracy cards controlled by that player
/// must be revealed to all players. At the end of each game, all face-down conspiracy cards must
/// be revealed to all players.
///
/// # Notes
///
/// 702.106e’s reveal of a leaving player’s face-down conspiracies runs first in the chain below,
/// before their objects leave the game.
///
/// Implemented here: all objects owned by a player who left leave the game, objects still
/// controlled by that player are exiled, and priority passes to the next player in turn order
/// who’s still in the game. Not implemented: “any effects which give that player control of any
/// objects or players end”; “Then, if that player controlled any objects on the stack not
/// represented by cards, those objects cease to exist”.
///
/// Zones are spawned in `mtds/game_builder/spawn_game.rs`: exile is one ownerless zone shared
/// by all players (400.1); the battlefield is still per-player (a 400.1 difference, queued).
pub fn r800_4a_priority_of_a_player_who_left() -> ScheduleConfigs<ScheduleSystem> {
    (
        reveal_face_down_conspiracies_of_players_who_left,
        objects_owned_by_players_who_left,
        objects_controlled_by_players_who_left_are_exiled,
        priority_passes_to_the_next_player_still_in_the_game,
    )
        .chain()
}

fn reveal_face_down_conspiracies_of_players_who_left(
    mut revealed: MessageWriter<Did<events::TurnFaceUp>>,
    players: players::Players,
    mut conspiracies: Query<(
        Entity,
        &cards::Owner,
        Option<&cards::Controller>,
        &mut cards::Designations,
    )>,
) {
    let players_who_left = players.players_who_left();
    for (card, owner, controller, mut held) in &mut conspiracies {
        let controller_or_owner = controller.map_or(**owner, |held| **held);
        if players_who_left.contains(&controller_or_owner) && held.remove(FACE_DOWN_CONSPIRACY) {
            bevy::log::trace!(
                target: "verdigris::702.106e",
                ?card,
                "a player who controls a face-down conspiracy card leaves the game, so it is revealed to all players"
            );
            revealed.write(Did(events::TurnFaceUp {
                permanent: card,
                cause: REVEAL_CAUSE,
                counters: Vec::new(),
            }));
        }
    }
}

fn objects_owned_by_players_who_left(
    mut commands: Commands,
    players: players::Players,
    objects: Query<(Entity, &cards::Owner), With<zones::InZone>>,
) {
    let players_who_left = players.players_who_left();
    for (object, owner) in &objects {
        if players_who_left.contains(&**owner) {
            commands.entity(object).despawn();
        }
    }
}

fn objects_controlled_by_players_who_left_are_exiled(
    mut zone_moves: MessageWriter<Attempt<events::MoveToZone>>,
    players: players::Players,
    objects: Query<(Entity, &cards::Owner, &cards::Controller, &zones::InZone)>,
    zones: zones::ZoneLookup,
) {
    let players_who_left = players.players_who_left();
    for (object, owner, controller, in_zone) in &objects {
        if players_who_left.contains(&**controller) && !players_who_left.contains(&**owner) {
            let Some(exile) = zones.find(EXILE, None) else {
                continue;
            };
            zone_moves.write(Attempt(events::MoveToZone {
                exiled_by: None,
                object,
                from: Some(**in_zone),
                to: exile,
                cause: CAUSE,
                counters: Vec::new(),
                is_entering_tapped: false,
                enters_face: None,
                then: None,
            }));
        }
    }
}

fn priority_passes_to_the_next_player_still_in_the_game(mut game: GameMut) {
    let Some(holder) = game.priority_holder() else {
        return;
    };
    if holder.is_still_in_the_game() {
        return;
    }
    if let Some(next) = holder.next_in_turn_order() {
        game.pass_priority_to(next.id);
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::*;
    use crate::zones;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND, LIBRARY};

    #[test]
    fn priority_passes_on_when_its_holder_concedes() -> TestResult {
        let (mut game, [p1, p2, p3]) =
            MockGame::new([P1.battlefield_owned_by(&P2, [GRIZZLY_BEARS]), P2, P3]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.concede()])?;

        assert_eq!(game.priority_player(), Some(p2.id));
        assert_eq!(game.zone_entity(p1, EXILE), game.zone_entity(p2, EXILE));
        assert_eq!(game.zone_entity(p2, EXILE), game.zone_entity(p3, EXILE));
        assert!(game.moved(bears).to(EXILE).of(p2));
        assert!(game.player(p2).cards_in(EXILE).exactly::<1>(GRIZZLY_BEARS).is_ok());
        let zone_names: [zones::ZoneName; 5] = [
            *BATTLEFIELD,
            *HAND,
            *LIBRARY,
            *GRAVEYARD,
            zones::ZoneName::Exile,
        ];
        for zone in zone_names {
            for player in [p1, p2, p3] {
                assert!(!game.card(bears).is_in(zone).of(player));
            }
        }
        game.play([p2.pass_priority(), p3.pass_priority()])?;
        assert!(game.moved(bears).to(EXILE).of(p2));
        assert!(game.player(p2).cards_in(EXILE).exactly::<1>(GRIZZLY_BEARS).is_ok());
        Ok(())
    }

    #[test]
    fn priority_passes_on_when_its_holder_loses_to_a_state_based_action() -> TestResult {
        let (mut game, [p1, _p2, p3]) = MockGame::new([P1, P2.life(0), P3]);

        game.play([p1.pass_priority()])?;

        assert_eq!(game.priority_player(), Some(p3.id));
        Ok(())
    }
}
