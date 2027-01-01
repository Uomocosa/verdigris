use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::resource::Resource;
use magic_vocabulary::logic::{EventById, Outcome};
use std::collections::HashMap;

use crate::players;
use crate::plugins;

#[derive(Resource)]
pub struct WasmRule {
    pub id: String,
    pub(crate) module: Option<wasmi::Module>,
    pub(crate) fuel: u64,
    pub(crate) rule: String,
    pub(crate) handle_by_player: HashMap<players::PlayerId, u32>,
    pub(crate) player_by_handle: HashMap<u32, players::PlayerId>,
    pub(crate) next_handle: u32,
    pub(crate) name_budget_left: usize,
    pub(crate) last_questions: Vec<plugins::PendingQuestion>,
    pub errors: Vec<String>,
}

impl WasmRule {
    #[must_use]
    pub fn from_wasm(wasm: &[u8], fuel: u64) -> Self {
        Self::from_wasm_for_rule("701.17a", wasm, fuel)
    }
}

#[atomic_delegates]
impl WasmRule {
    pub fn from_wasm_for_rule(id: &str, wasm: &[u8], fuel: u64) -> Self {}
}

#[atomic_delegates]
impl WasmRule {
    pub fn run(&mut self, mills: &[(players::PlayerId, u32)]) -> Result<Outcome, String> {}

    pub fn run_events(&mut self, events: &[EventById]) -> Result<plugins::CarriedOutcome, String> {}

    pub fn run_events_game(
        &mut self,
        events: &[EventById],
        game: magic_engine::Game,
        snapshot: Option<&plugins::GameSnapshot<'_, '_>>,
    ) -> Result<plugins::CarriedOutcome, String> {
    }
}

#[atomic_delegates]
impl WasmRule {
    pub(crate) fn decode(&mut self, bytes: &[u8]) -> Result<plugins::CarriedOutcome, String> {}

    pub(crate) fn translate_outcome(&self, outcome: &Outcome) -> Result<Outcome, String> {}

    pub(crate) fn translate_questions(
        &self,
        guest_questions: Vec<verdigris_plugin::GuestQuestion>,
    ) -> Result<Vec<plugins::PendingQuestion>, String> {
    }

    pub(crate) fn validate(&self, outcome: &Outcome) -> Result<(), String> {}

    pub(crate) fn handle_for(&mut self, player: players::PlayerId) -> u32 {}

    pub(crate) fn translate_player(
        &self,
        player: magic_vocabulary::terms::PlayerId,
    ) -> Result<players::PlayerId, String> {
    }

    pub(crate) fn by_id<E>(event: &E) -> magic_vocabulary::logic::EventById
    where
        E: magic_vocabulary::logic::event::Event + magic_vocabulary::logic::EventArgs,
    {
    }

    pub(crate) fn translate_zone(
        &self,
        zone: magic_vocabulary::terms::Zone,
    ) -> Result<magic_vocabulary::terms::Zone, String> {
    }
}

#[rustfmt::skip]
impl WasmRule {
    pub(crate) fn handle_for_entity(&mut self, entity: bevy::prelude::Entity) -> u32 { self.handle_for(players::PlayerId(entity)) }
    pub(crate) fn translate_entity(&self, entity: bevy::prelude::Entity) -> Result<bevy::prelude::Entity, String> { Ok(*self.translate_player(magic_vocabulary::terms::PlayerId(entity))?) }
}

impl WasmRule {
    pub(crate) fn translate_subject(
        &self,
        subject: magic_vocabulary::terms::Subject,
    ) -> Result<magic_vocabulary::terms::Subject, String> {
        match subject {
            magic_vocabulary::terms::Subject::One(magic_vocabulary::terms::ArgRef::Entity(
                entity,
            )) => Ok(magic_vocabulary::terms::Subject::One(
                magic_vocabulary::terms::ArgRef::Entity(
                    *self.translate_player(magic_vocabulary::terms::PlayerId(entity))?,
                ),
            )),
            other => Ok(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use bevy::prelude::Entity;
    use magic_vocabulary::logic::{Action, PutObjects};

    use crate::players;
    use crate::plugins::WasmRule;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(11));
        let mut wasm = WasmRule::from_wasm(
            &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
            1_000_000,
        );
        assert_eq!(wasm.errors.len(), 0);
        let outcome = wasm.run(&[(player, 5)]).unwrap();
        assert_eq!(outcome.actions.len(), 1);
        assert_eq!(
            outcome.actions.first(),
            Some(&Action::Put {
                objects: PutObjects::TopOf {
                    zone: magic_vocabulary::LIBRARY.of(player).into(),
                    count: 5,
                },
                zone: magic_vocabulary::EXILE.of(player),
            })
        );
        let guest_subject = magic_vocabulary::terms::Subject::One(
            magic_vocabulary::terms::ArgRef::Entity(Entity::from_bits(1)),
        );
        assert_eq!(
            wasm.translate_subject(guest_subject),
            Ok(magic_vocabulary::terms::Subject::One(
                magic_vocabulary::terms::ArgRef::Entity(*player)
            )),
            "the first issued handle is 1, for this player"
        );
        assert!(
            wasm.translate_subject(magic_vocabulary::terms::Subject::One(
                magic_vocabulary::terms::ArgRef::Entity(Entity::from_bits(424_242))
            ))
            .is_err(),
            "an unknown handle inside a subject is refused"
        );
        let named = WasmRule::from_wasm_for_rule(
            "119.3",
            &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
            1_000_000,
        );
        assert_eq!(named.id, "119.3");
        assert_eq!(named.errors.len(), 0);
    }
}
