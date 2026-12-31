use crate::players;
use crate::plugins;

pub fn handle_for(wasm: &mut plugins::WasmRule, player: players::PlayerId) -> u32 {
    if let Some(handle) = wasm.handle_by_player.get(&player) {
        return *handle;
    }
    let handle = wasm.next_handle;
    wasm.next_handle = wasm.next_handle.saturating_add(1).max(1);
    wasm.handle_by_player.insert(player, handle);
    wasm.player_by_handle.insert(handle, player);
    handle
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::plugins::WasmRule;

    use super::handle_for;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(5));
        let mut wasm = WasmRule::from_wasm(&[], 10, 0);
        assert_eq!(handle_for(&mut wasm, player), 1);
        assert_eq!(handle_for(&mut wasm, player), 1);
        let wide = players::PlayerId(Entity::from_bits((1_u64 << 40) | 9));
        let wide_handle = handle_for(&mut wasm, wide);
        assert_eq!(
            wide_handle, 2,
            "a handle is issued, never the entity bits truncated"
        );
        assert_eq!(wasm.player_by_handle.get(&wide_handle), Some(&wide));
        assert_eq!(wasm.player_by_handle.get(&1), Some(&player));
    }
}
