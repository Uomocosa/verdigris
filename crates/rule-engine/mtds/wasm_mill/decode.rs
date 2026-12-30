use vocabulary::logic::{Action, Outcome, PutObjects};

use crate::sdk;

pub fn decode(wasm: &sdk::WasmMill, bytes: &[u8]) -> Result<Outcome, String> {
    let (outcome, rest) = postcard::take_from_bytes::<Outcome>(bytes)
        .map_err(|error| format!("the guest output is not an outcome: {error}"))?;
    if !rest.is_empty() {
        return Err(String::from("the guest output has trailing bytes"));
    }
    let mut actions = Vec::new();
    for action in outcome.actions {
        actions.push(match action {
            Action::Put { objects, zone } => Action::Put {
                objects: match objects {
                    PutObjects::Cards(_) => {
                        return Err(String::from(
                            "the guest named specific cards, which it was never handed",
                        ));
                    }
                    PutObjects::TopOf { zone, count } => PutObjects::TopOf {
                        zone: wasm.translate_zone(zone)?,
                        count,
                    },
                },
                zone: wasm.translate_zone(zone)?,
            },
            Action::LoseGame { player } => Action::LoseGame {
                player: wasm.translate_player(player)?,
            },
            Action::LoseLife { player, amount } => Action::LoseLife {
                player: wasm.translate_player(player)?,
                amount,
            },
        });
    }
    Ok(Outcome { actions })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use vocabulary::prelude::{EXILE, LIBRARY, put, top};

    use crate::players;
    use crate::sdk::WasmMill;

    use super::decode;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(9));
        let mut wasm = WasmMill::from_wasm(&[], 10, 0);
        let handle = wasm.handle_for(player);
        let guest_player = vocabulary::terms::PlayerId(Entity::from_bits(u64::from(handle)));
        let outcome = put(top(5).of(LIBRARY.of(guest_player))).into(EXILE.of(guest_player));
        let bytes = postcard::to_allocvec(&outcome).unwrap();
        let decoded = decode(&wasm, &bytes).unwrap();
        assert_eq!(decoded.actions.len(), 1);
        assert_eq!(
            decoded,
            put(top(5).of(LIBRARY.of(player))).into(EXILE.of(player))
        );
        assert!(
            decode(&wasm, &[0x80]).is_err(),
            "truncated bytes are refused"
        );
        let mut trailing = bytes;
        trailing.push(0);
        assert!(
            decode(&wasm, &trailing).is_err(),
            "trailing bytes are refused"
        );
    }
}
