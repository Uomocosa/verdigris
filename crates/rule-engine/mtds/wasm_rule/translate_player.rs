use magic_vocabulary::terms::PlayerId;

use crate::players;
use crate::plugins;

pub fn translate_player(
    wasm: &plugins::WasmRule,
    player: PlayerId,
) -> Result<players::PlayerId, String> {
    let handle = u32::try_from(player.to_bits())
        .map_err(|_| format!("the guest named unknown player handle {}", player.to_bits()))?;
    wasm.player_by_handle
        .get(&handle)
        .copied()
        .ok_or_else(|| format!("the guest named unknown player handle {handle}"))
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use magic_vocabulary::terms::PlayerId;

    use crate::players;
    use crate::plugins::WasmRule;

    use super::translate_player;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(9));
        let mut wasm = WasmRule::from_wasm(&[], 10, 0);
        let handle = wasm.handle_for(player);
        assert_eq!(
            translate_player(&wasm, PlayerId(Entity::from_bits(u64::from(handle)))),
            Ok(player)
        );
        assert!(
            translate_player(&wasm, PlayerId(Entity::from_bits(424_242))).is_err(),
            "a handle the host never issued is refused"
        );
    }
}
