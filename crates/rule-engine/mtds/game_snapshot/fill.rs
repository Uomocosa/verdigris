use bevy::prelude::Entity;
use verdigris_plugin::GuestAnswer;

use crate::plugins;

pub fn fill<F>(
    snapshot: &plugins::GameSnapshot,
    handle_for: &mut F,
    rule_id: magic_vocabulary::terms::ChoiceId,
) -> magic_engine::Game<'static>
where
    F: FnMut(Entity) -> u32,
{
    let mut players = Vec::new();
    for view in snapshot.players.still_in_the_game() {
        let mut counters: Vec<(magic_vocabulary::terms::CounterId, u32)> = snapshot
            .counters
            .get(*view.id)
            .map_or_default(|held| held.iter().map(|(kind, amount)| (*kind, *amount)).collect());
        counters.sort_by(|(left_kind, _), (right_kind, _)| str::cmp(left_kind, right_kind));
        players.push(magic_engine::PlayerSnapshot {
            handle: handle_for(*view.id),
            life: view.life(),
            counters,
        });
    }
    let state = snapshot.turn_state.single_inner().ok();
    let active_player = state.and_then(|state| {
        snapshot
            .players
            .is_still_in_the_game(state.turn.active)
            .then(|| handle_for(*state.turn.active))
    });
    let priority_holder = state.and_then(|state| {
        state
            .priority
            .holder
            .filter(|holder| snapshot.players.is_still_in_the_game(*holder))
            .map(|holder| handle_for(*holder))
    });
    let step = state.map(|state| state.turn.step);
    let mut permanents = Vec::new();
    for (entity, controller, owner, face_down, world_since) in snapshot.permanents.iter() {
        let current = snapshot.rules.characteristics(entity, false);
        let names = if current.name.is_empty() {
            Vec::new()
        } else {
            vec![current.name.clone()]
        };
        permanents.push(magic_engine::Permanent {
            handle: handle_for(entity),
            names,
            controller: handle_for(current.controller.map_or(***controller, |live| *live)),
            owner: handle_for(***owner),
            face_down: face_down.is_some(),
            types: current.types.clone(),
            supertypes: current.supertypes.clone(),
            subtypes: current.subtypes.iter_known().collect(),
            colors: current.colors.clone(),
            keywords: current.keywords.iter().map(|keyword| keyword.id).collect(),
            power: current.power_toughness.map(|pt| pt.power),
            toughness: current.power_toughness.map(|pt| pt.toughness),
            loyalty: current.loyalty,
            world_since: world_since.map(|since| **since),
        });
    }
    let mut answers = Vec::new();
    for stored in snapshot.answers() {
        answers.push(GuestAnswer {
            id: stored.id,
            player: handle_for(*stored.player),
            among: stored.among.iter().map(|entity| handle_for(*entity)).collect(),
            chosen: vec![handle_for(stored.chosen)],
        });
    }
    magic_engine::Game {
        players,
        active_player,
        priority_holder,
        step,
        permanents,
        answers,
        rule_id,
        reads: None,
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::HAND;
    use crate::mana;
    use crate::plugins::GameSnapshot;
    use crate::testing::*;

    use super::fill;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([CARESS_OF_PHYREXIA]).mana_pool(mana![3, B, B]),
            P2,
        ]);
        let [caress] = game.player(p1).cards_in(HAND).exactly::<1>(CARESS_OF_PHYREXIA)?;
        game.play([
            p1.cast(caress).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.app
            .world_mut()
            .run_system_once(|snapshot: GameSnapshot| {
                let mut next = 1_u32;
                let filled = fill(
                    &snapshot,
                    &mut |_entity: Entity| {
                        let handle = next;
                        next = next.saturating_add(1);
                        handle
                    },
                    magic_vocabulary::terms::ChoiceId("test/fill"),
                );
                assert_eq!(
                    filled.rule_id,
                    magic_vocabulary::terms::ChoiceId("test/fill")
                );
                assert_eq!(filled.permanents.len(), 1);
                assert_eq!(
                    filled.permanents.first().and_then(|live| live.names.first()),
                    Some(&magic_vocabulary::terms::CardName::from("Grizzly Bears"))
                );
                assert_eq!(
                    filled.players.get(1).map(|player| player.counters.clone()),
                    Some(vec![(magic_vocabulary::POISON, 3)])
                );
            })
            .unwrap();
        Ok(())
    }
}
