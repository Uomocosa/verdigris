const MAX_MEMORY: usize = 16 * 1024 * 1024;

pub fn call(
    module: &wasmi::Module,
    fuel: u64,
    rule: &str,
    input: &[u8],
    max_output: u32,
) -> Result<Vec<u8>, String> {
    let engine = module.engine().clone();
    let limits =
        wasmi::StoreLimitsBuilder::new().memory_size(MAX_MEMORY).trap_on_grow_failure(true).build();
    let mut store = wasmi::Store::new(&engine, limits);
    store.limiter(|limits| limits);
    store.set_fuel(fuel).map_err(|error| format!("setting fuel: {error}"))?;
    let instance = wasmi::Linker::new(&engine)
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
    use crate::plugins::WasmGuest;
    use crate::testing;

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
        let bytes = call(&module, 1_000_000, "119.3", &input, 1_000_000).unwrap();
        assert!(!bytes.is_empty(), "an outcomeless call still answers bytes");
        assert!(
            call(&module, 1_000_000, "119.3", &input, 0).is_err(),
            "over the output limit"
        );
        assert!(
            call(&module, 10, "119.3", &input, 1_000_000).is_err(),
            "out of fuel"
        );
        let unknown = call(&module, 1_000_000, "no/such-rule", &input, 1_000_000).unwrap_err();
        assert!(
            unknown.contains("unknown rule"),
            "an unknown rule is an error, never an empty reply: {unknown}"
        );
        let undecodable = call(&module, 1_000_000, "119.3", &[0xFF], 1_000_000).unwrap_err();
        assert!(
            undecodable.contains("cannot decode"),
            "an undecodable call is an error: {undecodable}"
        );
    }
}
