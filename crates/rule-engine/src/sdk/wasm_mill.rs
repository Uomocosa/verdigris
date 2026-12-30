use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::resource::Resource;
use magic_vocabulary::logic::Outcome;
use std::collections::HashMap;

use crate::players;

#[derive(Resource)]
pub struct WasmMill {
    pub(crate) module: Option<wasmi::Module>,
    pub(crate) fuel: u64,
    pub(crate) switch: u32,
    pub(crate) handle_by_player: HashMap<players::PlayerId, u32>,
    pub(crate) player_by_handle: HashMap<u32, players::PlayerId>,
    pub(crate) next_handle: u32,
    pub(crate) name_budget_left: usize,
    pub errors: Vec<String>,
}

#[atomic_delegates]
impl WasmMill {
    pub fn from_wasm(wasm: &[u8], fuel: u64, switch: u32) -> Self {}
}

#[atomic_delegates]
impl WasmMill {
    pub fn run(&mut self, mills: &[(players::PlayerId, u32)]) -> Result<Outcome, String> {}
}

#[atomic_delegates]
impl WasmMill {
    pub(crate) fn decode(&mut self, bytes: &[u8]) -> Result<Outcome, String> {}

    pub(crate) fn handle_for(&mut self, player: players::PlayerId) -> u32 {}

    pub(crate) fn translate_player(
        &self,
        player: magic_vocabulary::terms::PlayerId,
    ) -> Result<players::PlayerId, String> {
    }

    pub(crate) fn translate_zone(
        &self,
        zone: magic_vocabulary::terms::Zone,
    ) -> Result<magic_vocabulary::terms::Zone, String> {
    }
}

impl WasmMill {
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
    use bevy::prelude::Entity;
    use magic_vocabulary::logic::{Action, PutObjects};

    use crate::players;
    use crate::sdk::WasmMill;

    const GUEST: &[u8] =
        include_bytes!("../../tests/fixtures/wasm_mill_guest/mill_into_exile.wasm");

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(11));
        let mut wasm = WasmMill::from_wasm(GUEST, 1_000_000, 0);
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
        let unknown = wasm.run(&[(player, 1)]).unwrap();
        assert_eq!(unknown.actions.len(), 1);
        assert_eq!(
            outcome.actions.first().map(|action| matches!(action, Action::Put { .. })),
            Some(true)
        );
    }
}
