use atomic_delegate_macros::atomic_delegates;

pub struct WasmGuest;

#[atomic_delegates]
impl WasmGuest {
    #[must_use]
    pub fn load_module(wasm: &[u8], what: &str) -> (Option<wasmi::Module>, Vec<String>) {}

    pub fn call(
        module: &wasmi::Module,
        fuel: u64,
        input: &[u8],
        max_output: u32,
    ) -> Result<Vec<u8>, String> {
    }
}

#[cfg(test)]
mod tests {
    use super::WasmGuest;

    const GUEST: &[u8] =
        include_bytes!("../../tests/fixtures/wasm_mill_guest/mill_into_exile.wasm");

    #[test]
    fn test_usage() {
        let (module, errors) = WasmGuest::load_module(&[], "wasm cards");
        assert!(module.is_none());
        assert_eq!(errors.len(), 1);
        assert!(
            errors.first().is_some_and(|error| error.contains("wasm cards")),
            "the error names the guest: {errors:?}"
        );
        let (module, errors) = WasmGuest::load_module(GUEST, "wasm mill");
        assert_eq!(errors.len(), 0);
        let module = module.unwrap();
        let input = postcard::to_allocvec(&(
            0_u32,
            verdigris_plugin::Call {
                events: Vec::new(),
                game: verdigris_plugin::Game::default(),
            },
        ))
        .unwrap();
        let bytes = WasmGuest::call(&module, 1_000_000, &input, 1_000_000).unwrap();
        assert!(!bytes.is_empty(), "an outcomeless call still answers bytes");
        let handle_player = magic_vocabulary::terms::PlayerId(bevy::prelude::Entity::from_bits(1));
        let loss_input = postcard::to_allocvec(&(
            5_u32,
            verdigris_plugin::Call {
                events: vec![magic_vocabulary::logic::EventById::lose_life(
                    handle_player,
                    3,
                )],
                game: verdigris_plugin::Game::default(),
            },
        ))
        .unwrap();
        let loss_bytes = WasmGuest::call(&module, 1_000_000, &loss_input, 1_000_000).unwrap();
        let reply: verdigris_plugin::Reply = postcard::from_bytes(&loss_bytes).unwrap();
        let outcome = reply.outcome;
        assert_eq!(
            outcome.actions,
            vec![magic_vocabulary::logic::Action::ChangeNumber {
                subject: bevy::prelude::Entity::from_bits(1),
                number: <magic_vocabulary::terms::Life as magic_vocabulary::logic::ComponentIdentity>::ID,
                delta: -3,
            }]
        );
        assert!(
            WasmGuest::call(&module, 1_000_000, &input, 0).is_err(),
            "over the output limit"
        );
        assert!(
            WasmGuest::call(&module, 10, &input, 1_000_000).is_err(),
            "out of fuel"
        );
    }
}
