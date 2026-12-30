use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::resource::Resource;
use std::collections::HashMap;

use crate::players;
use crate::sdk;
use crate::zones;

#[derive(Resource)]
pub struct WasmMill {
    pub(crate) module: Option<wasmi::Module>,
    pub(crate) fuel: u64,
    pub(crate) switch: u32,
    pub(crate) handle_by_player: HashMap<players::PlayerId, u32>,
    pub(crate) player_by_handle: HashMap<u32, players::PlayerId>,
    pub(crate) next_handle: u32,
    pub errors: Vec<String>,
}

#[atomic_delegates]
impl WasmMill {
    pub fn from_wasm(wasm: &[u8], fuel: u64, switch: u32) -> Self {}
}

#[atomic_delegates]
impl WasmMill {
    pub fn run(&mut self, mills: &[(players::PlayerId, u32)]) -> Result<sdk::Outcome, String> {}
}

impl WasmMill {
    pub(crate) fn zone_of(code: u32) -> Result<sdk::OwnedZone, String> {
        match code {
            1 => Ok(sdk::OwnedZone(zones::ZoneName::Library)),
            2 => Ok(sdk::OwnedZone(zones::ZoneName::Hand)),
            3 => Ok(sdk::OwnedZone(zones::ZoneName::Battlefield)),
            4 => Ok(sdk::OwnedZone(zones::ZoneName::Graveyard)),
            5 => Ok(sdk::OwnedZone(zones::ZoneName::Exile)),
            6 => Err(String::from(
                "the guest named the stack, which put cannot reach",
            )),
            7 => Ok(sdk::OwnedZone(zones::ZoneName::Command)),
            other => Err(format!("the guest named unknown zone code {other}")),
        }
    }
}

#[atomic_delegates]
impl WasmMill {
    pub(crate) fn decode(&self, bytes: &[u8]) -> Result<sdk::Outcome, String> {}

    pub(crate) fn u32_at(bytes: &[u8], at: &mut usize) -> Result<u32, String> {}

    pub(crate) fn handle_for(&mut self, player: players::PlayerId) -> u32 {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::WasmMill;
    use crate::zones;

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
            Some(&crate::sdk::Action::Put {
                objects: crate::sdk::PutObjects::TopOf {
                    zone: crate::sdk::OwnedZone(zones::ZoneName::Library).of(player),
                    count: 5,
                },
                zone: crate::sdk::OwnedZone(zones::ZoneName::Exile).of(player),
            })
        );
        let unknown = wasm.run(&[(player, 1)]).unwrap();
        assert_eq!(unknown.actions.len(), 1);
    }
}
