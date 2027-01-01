use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Entity, Query};

use crate::AnswerStore;
use crate::StoredAnswer;
use crate::counters;
use crate::players;
use crate::plugins;
use crate::rules;
use crate::turns;

#[derive(SystemParam, Clone, Copy)]
pub struct GameSnapshot<'w, 's> {
    pub players: players::Players<'w, 's>,
    pub rules: rules::Rules<'w, 's>,
    pub turn_state: Query<'w, 's, &'static turns::TurnState>,
    pub permanents: plugins::BattlefieldPermanents<'w, 's>,
    pub answers: Query<'w, 's, &'static AnswerStore>,
    pub counters: Query<'w, 's, &'static counters::Counters>,
}

#[atomic_delegates]
impl GameSnapshot<'_, '_> {
    pub fn fill<F>(
        &self,
        handle_for: &mut F,
        rule_id: magic_vocabulary::terms::ChoiceId,
    ) -> magic_engine::Game<'static>
    where
        F: FnMut(Entity) -> u32,
    {
    }

    #[must_use]
    pub fn read_players<F>(&self, handle_for: &mut F) -> Vec<magic_engine::PlayerSnapshot>
    where
        F: FnMut(Entity) -> u32,
    {
    }

    #[must_use]
    pub fn read_all<F>(
        &self,
        filter: &magic_vocabulary::logic::Filter,
        handle_for: &mut F,
    ) -> Result<Vec<magic_engine::ObjectSnapshot>, verdigris_plugin::ReadError>
    where
        F: FnMut(Entity) -> u32,
    {
    }

    #[must_use]
    pub fn read_active_player<F>(&self, handle_for: &mut F) -> Option<u32>
    where
        F: FnMut(Entity) -> u32,
    {
    }

    #[must_use]
    pub fn answers(&self) -> Vec<StoredAnswer> {}

    pub fn forget_asked(&self, asked: &[plugins::PendingQuestion]) {}
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;
    use magic_vocabulary::card_text::with;
    use magic_vocabulary::keywords::flying;
    use magic_vocabulary::prelude::creature;

    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND};

    use super::GameSnapshot;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([JUMP]).mana_pool(mana![U]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [jump] = game.player(p1).cards_in(HAND).exactly::<1>(JUMP)?;
        game.play([
            p1.cast(jump).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.app
            .world_mut()
            .run_system_once(move |snapshot: GameSnapshot| {
                let mut next = 1_u32;
                let mut by_entity = std::collections::HashMap::new();
                let mut handle_for = |entity: Entity| {
                    *by_entity.entry(entity).or_insert_with(|| {
                        let handle = next;
                        next = next.saturating_add(1);
                        handle
                    })
                };
                let game = snapshot.fill(
                    &mut handle_for,
                    magic_vocabulary::terms::ChoiceId("test/fill"),
                );
                assert_eq!(game.players.len(), 2);
                assert_eq!(game.players.first().map(|player| player.life), Some(20));
                let flying = game.all(creature() & with(flying().id));
                assert_eq!(
                    flying.len(),
                    1,
                    "613.1: Jump grants flying now, so the filled GameToBeDeleted sees it"
                );
                let kept = flying.first().expect("the flying creature");
                assert_eq!(
                    game.permanents
                        .iter()
                        .find(|permanent| permanent.handle
                            == u32::try_from(kept.entity.to_bits()).unwrap_or_default())
                        .map(|permanent| permanent.toughness),
                    Some(Some(2))
                );
            })
            .unwrap();
        Ok(())
    }
}
