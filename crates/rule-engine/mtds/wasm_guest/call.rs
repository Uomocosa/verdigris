use crate::plugins;

const MAX_MEMORY: usize = 16 * 1024 * 1024;

pub fn call(
    module: &wasmi::Module,
    fuel: u64,
    rule: &str,
    input: &[u8],
    max_output: u32,
    reads: Option<plugins::WasmReads<'_, '_, '_>>,
) -> Result<Vec<u8>, String> {
    let engine = module.engine().clone();
    let limits =
        wasmi::StoreLimitsBuilder::new().memory_size(MAX_MEMORY).trap_on_grow_failure(true).build();
    let mut store = wasmi::Store::new(
        &engine,
        plugins::HostData {
            limits,
            rule: rule.to_string(),
            reads,
        },
    );
    store.limiter(|data: &mut plugins::HostData<'_, '_, '_>| &mut data.limits);
    store.set_fuel(fuel).map_err(|error| format!("setting fuel: {error}"))?;
    let linker = plugins::WasmGuest::linker(&engine)?;
    let instance = linker
        .instantiate_and_start(&mut store, module)
        .map_err(|error| format!("instantiating the guest: {error}"))?;
    let memory = instance
        .get_memory(&store, "memory")
        .ok_or_else(|| String::from("the guest exports no memory"))?;
    let realloc = instance
        .get_typed_func::<(u32, u32, u32, u32), u32>(&store, "cabi_realloc")
        .map_err(|error| format!("the guest exports no cabi_realloc: {error}"))?;
    let answer = instance
        .get_typed_func::<(u32, u32, u32, u32), u32>(&store, "answer")
        .map_err(|error| format!("the guest exports no answer: {error}"))?;
    let mut hand_over = |bytes: &[u8]| -> Result<(u32, u32), String> {
        let len = u32::try_from(bytes.len()).map_err(|_| String::from("input too large"))?;
        let ptr = realloc
            .call(&mut store, (0, 0, 1, len.max(1)))
            .map_err(|error| format!("allocating guest input: {error}"))?;
        let ptr_usize =
            usize::try_from(ptr).map_err(|_| String::from("the guest returned a bad pointer"))?;
        memory
            .write(&mut store, ptr_usize, bytes)
            .map_err(|error| format!("writing the guest input: {error}"))?;
        Ok((ptr, len))
    };
    let (rule_ptr, rule_len) = hand_over(rule.as_bytes())?;
    let (input_ptr, input_len) = hand_over(input)?;
    let returned = answer
        .call(&mut store, (rule_ptr, rule_len, input_ptr, input_len))
        .map_err(|error| format!("the guest trapped: {error}"))?;
    let returned_usize =
        usize::try_from(returned).map_err(|_| String::from("the guest returned a bad pointer"))?;
    let mut header = [0_u8; 12];
    memory
        .read(&store, returned_usize, &mut header)
        .map_err(|error| format!("reading the guest result: {error}"))?;
    let word = |at: usize| -> Result<u32, String> {
        let bytes: [u8; 4] = header
            .get(at..at.saturating_add(4))
            .ok_or_else(|| String::from("the guest returned a bad result"))?
            .try_into()
            .map_err(|_| String::from("the guest returned a bad result"))?;
        Ok(u32::from_le_bytes(bytes))
    };
    let discriminant = word(0)?;
    let payload_ptr =
        usize::try_from(word(4)?).map_err(|_| String::from("the guest returned a bad pointer"))?;
    let payload_len =
        usize::try_from(word(8)?).map_err(|_| String::from("the guest returned a bad length"))?;
    let mut bytes = vec![0_u8; payload_len];
    memory
        .read(&store, payload_ptr, &mut bytes)
        .map_err(|error| format!("reading the guest output: {error}"))?;
    match discriminant {
        0 => {
            if u32::try_from(payload_len).map_or(true, |len| len > max_output) {
                return Err(format!(
                    "the guest output is {payload_len} bytes, over the limit"
                ));
            }
            Ok(bytes)
        }
        1 => Err(format!(
            "the guest answered an error for {rule}: {}",
            String::from_utf8_lossy(&bytes)
        )),
        other => Err(format!(
            "the guest returned a bad result discriminant {other}"
        )),
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::plugins::{self, WasmGuest, WasmRule};
    use crate::testing;
    use crate::testing::*;

    use super::call;

    #[test]
    fn test_usage() {
        let guest = testing::wasm_guest_bytes("wasm_mill_guest").unwrap();
        let (module, errors) = WasmGuest::load_module(&guest, "wasm mill");
        assert_eq!(errors.len(), 0);
        let module = module.unwrap();
        let input = postcard::to_allocvec(&verdigris_plugin::Call {
            events: Vec::new(),
            game: magic_engine::Game::default(),
        })
        .unwrap();
        let bytes = call(&module, 1_000_000, "119.3", &input, 1_000_000, None).unwrap();
        assert!(!bytes.is_empty(), "an outcomeless call still answers bytes");
        assert!(
            call(&module, 1_000_000, "119.3", &input, 0, None).is_err(),
            "over the output limit"
        );
        assert!(
            call(&module, 10, "119.3", &input, 1_000_000, None).is_err(),
            "out of fuel"
        );
        let unknown =
            call(&module, 1_000_000, "no/such-rule", &input, 1_000_000, None).unwrap_err();
        assert!(
            unknown.contains("unknown rule"),
            "an unknown rule is an error, never an empty reply: {unknown}"
        );
        let undecodable = call(&module, 1_000_000, "119.3", &[0xFF], 1_000_000, None).unwrap_err();
        assert!(
            undecodable.contains("cannot decode"),
            "an undecodable call is an error: {undecodable}"
        );
    }

    #[test]
    fn tapped_and_untapped_creatures_from_wasm_in_one_call() -> TestResult {
        fn put_by_wasm_rule(
            game: &mut MockGame,
            rule: &'static str,
        ) -> magic_vocabulary::logic::Outcome {
            game.app
                .world_mut()
                .run_system_once(move |snapshot: plugins::GameSnapshot| {
                    let guest = testing::wasm_guest_bytes("wasm_mill_guest").unwrap();
                    let mut wasm = WasmRule::from_wasm_for_rule(rule, &guest, 1_000_000);
                    assert!(wasm.errors.is_empty(), "the guest loads: {:?}", wasm.errors);
                    let module = wasm.module.clone().expect("the guest module");
                    let input = postcard::to_allocvec(&verdigris_plugin::Call {
                        events: Vec::new(),
                        game: magic_engine::Game::default(),
                    })
                    .unwrap();
                    let reads = plugins::WasmReads {
                        snapshot,
                        guest: &mut wasm,
                        count: 0,
                    };
                    let reply_bytes =
                        call(&module, 1_000_000, rule, &input, 1_000_000, Some(reads))
                            .expect("the rule answers in one call");
                    let reply: verdigris_plugin::Reply =
                        postcard::from_bytes(&reply_bytes).expect("the reply decodes");
                    wasm.translate_outcome(&reply.outcome).expect("the outcome translates")
                })
                .unwrap()
        }

        let (mut game, [p1, p2]) = MockGame::builder().players([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [untapped_bear] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [tapped_bear] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        for (rule, bear) in [
            ("test/tapped-creatures", *tapped_bear),
            ("test/untapped-creatures", *untapped_bear),
        ] {
            assert_eq!(
                put_by_wasm_rule(&mut game, rule).actions,
                vec![magic_vocabulary::logic::Action::Put {
                    objects: magic_vocabulary::logic::PutObjects::Cards(vec![bear]),
                    zone: magic_vocabulary::prelude::GRAVEYARD.of(magic_vocabulary::prelude::OWNER),
                }],
                "{rule}"
            );
        }
        Ok(())
    }

    #[test]
    fn a_wasm_rule_reads_a_board_too_large_to_copy_within_the_test_fuel() -> TestResult {
        let (mut game, [_p1, _p2]) =
            MockGame::builder().players([P1.battlefield([GRIZZLY_BEARS; 60]), P2]);
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(|snapshot: plugins::GameSnapshot| {
                let guest = testing::wasm_guest_bytes("wasm_mill_guest").unwrap();
                let mut wasm = WasmRule::from_wasm_for_rule("704.5f", &guest, 1_000_000);
                let (outcome, _questions) = wasm
                    .run_events_game(&[], magic_engine::Game::default(), Some(&snapshot))
                    .expect("the rule answers within the fuel");
                assert_eq!(outcome.actions.len(), 1);
            })
            .unwrap();
        Ok(())
    }
}
