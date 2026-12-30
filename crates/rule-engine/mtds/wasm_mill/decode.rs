use crate::players;
use crate::sdk;
use crate::zones;

pub fn decode(wasm: &sdk::WasmMill, bytes: &[u8]) -> Result<sdk::Outcome, String> {
    let mut at = 0_usize;
    let count = sdk::WasmMill::u32_at(bytes, &mut at)?;
    let mut outcome = sdk::Outcome::nothing();
    for _ in 0..count {
        let kind = sdk::WasmMill::u32_at(bytes, &mut at)?;
        if kind != 1 {
            return Err(format!("the guest returned unknown action kind {kind}"));
        }
        let from_handle = sdk::WasmMill::u32_at(bytes, &mut at)?;
        let from: players::PlayerId = wasm
            .player_by_handle
            .get(&from_handle)
            .copied()
            .ok_or_else(|| format!("the guest named unknown player handle {from_handle}"))?;
        let amount = sdk::WasmMill::u32_at(bytes, &mut at)?;
        let zone = sdk::WasmMill::zone_of(sdk::WasmMill::u32_at(bytes, &mut at)?)?;
        let owner_handle = sdk::WasmMill::u32_at(bytes, &mut at)?;
        let owner: players::PlayerId = wasm
            .player_by_handle
            .get(&owner_handle)
            .copied()
            .ok_or_else(|| format!("the guest named unknown player handle {owner_handle}"))?;
        outcome = outcome.plus(
            &sdk::put(sdk::top(amount).of(sdk::OwnedZone(zones::ZoneName::Library).of(from)))
                .into(zone.of(owner)),
        );
    }
    if at != bytes.len() {
        return Err(String::from("the guest output has trailing bytes"));
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::WasmMill;

    use super::decode;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(9));
        let mut wasm = WasmMill::from_wasm(&[], 10, 0);
        wasm.handle_for(player);
        let mut bytes: Vec<u8> = Vec::new();
        for value in [1_u32, 1, 1, 5, 5, 1] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        let outcome = decode(&wasm, &bytes).unwrap();
        assert_eq!(outcome.actions.len(), 1);
        assert!(decode(&wasm, &[0]).is_err());
    }
}
