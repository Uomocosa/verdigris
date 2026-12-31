use bevy::prelude::Entity;
use magic_vocabulary::events::Mill;
use magic_vocabulary::logic::event::Event as _;
use magic_vocabulary::logic::{ArgValue, EventById, Outcome};
use magic_vocabulary::terms::PlayerId;

use crate::players;
use crate::plugins;

pub fn run(
    wasm: &mut plugins::WasmRule,
    mills: &[(players::PlayerId, u32)],
) -> Result<Outcome, String> {
    let events: Vec<EventById> = mills
        .iter()
        .map(|(player, amount)| EventById {
            id: Mill::ID,
            args: vec![
                (Mill::PLAYER, ArgValue::Player(PlayerId(**player))),
                (Mill::AMOUNT, ArgValue::Amount(*amount)),
            ],
        })
        .collect();
    let _ = Entity::PLACEHOLDER;
    let (outcome, _questions) = wasm.run_events(&events)?;
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use bevy::prelude::Entity;

    use crate::players;
    use crate::plugins::WasmRule;

    use super::run;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(3));
        let mut wasm = WasmRule::from_wasm(
            &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
            1_000_000,
        );
        let outcome = run(&mut wasm, &[(player, 2)]).unwrap();
        assert_eq!(outcome.actions.len(), 1);
        let mut looping = WasmRule::from_wasm_for_rule(
            "test/loop-forever",
            &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
            10_000,
        );
        assert!(run(&mut looping, &[(player, 2)]).is_err());
    }
}
