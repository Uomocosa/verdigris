use magic_vocabulary::terms::{ArgRef, PlayerId, Zone};

use crate::plugins;

pub fn translate_zone(wasm: &plugins::WasmRule, zone: Zone) -> Result<Zone, String> {
    match zone {
        Zone::Owned { name, of } => Ok(Zone::Owned {
            name,
            of: wasm.translate_subject(of)?,
        }),
        Zone::Battlefield { name, under } => {
            let under = match under {
                ArgRef::Entity(entity) => ArgRef::Entity(*wasm.translate_player(PlayerId(entity))?),
                other => other,
            };
            Ok(Zone::Battlefield { name, under })
        }
        shared => Ok(shared),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use magic_vocabulary::terms::Zone;

    use crate::players;
    use crate::plugins::WasmRule;

    use super::translate_zone;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(9));
        let mut wasm = WasmRule::from_wasm(&[], 10, 0);
        let handle = wasm.handle_for(player);
        let guest_player = magic_vocabulary::terms::PlayerId(Entity::from_bits(u64::from(handle)));
        assert_eq!(
            translate_zone(&wasm, magic_vocabulary::EXILE.of(guest_player)),
            Ok(magic_vocabulary::EXILE.of(player))
        );
        assert_eq!(translate_zone(&wasm, Zone::Exile), Ok(Zone::Exile));
    }
}
