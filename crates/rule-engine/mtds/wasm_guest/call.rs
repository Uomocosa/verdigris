const MAX_MEMORY: usize = 16 * 1024 * 1024;

pub fn call(
    module: &wasmi::Module,
    fuel: u64,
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
    let alloc = instance
        .get_typed_func::<u32, u32>(&store, "verdigris_alloc")
        .map_err(|error| format!("the guest exports no verdigris_alloc: {error}"))?;
    let guest_run = instance
        .get_typed_func::<(u32, u32), u64>(&store, "verdigris_run")
        .map_err(|error| format!("the guest exports no verdigris_run: {error}"))?;
    let input_len = u32::try_from(input.len()).map_err(|_| String::from("input too large"))?;
    let ptr = alloc
        .call(&mut store, input_len.max(1))
        .map_err(|error| format!("allocating guest input: {error}"))?;
    let ptr_usize =
        usize::try_from(ptr).map_err(|_| String::from("the guest returned a bad pointer"))?;
    memory
        .write(&mut store, ptr_usize, input)
        .map_err(|error| format!("writing the guest input: {error}"))?;
    let packed = guest_run
        .call(&mut store, (ptr, input_len))
        .map_err(|error| format!("the guest trapped: {error}"))?;
    let out_ptr = u32::try_from(packed & 0xffff_ffff)
        .map_err(|_| String::from("the guest returned a bad pointer"))?;
    let out_len =
        u32::try_from(packed >> 32).map_err(|_| String::from("the guest returned a bad length"))?;
    if out_len > max_output {
        return Err(format!(
            "the guest output is {out_len} bytes, over the limit"
        ));
    }
    let out_ptr_usize =
        usize::try_from(out_ptr).map_err(|_| String::from("the guest returned a bad pointer"))?;
    let out_len_usize =
        usize::try_from(out_len).map_err(|_| String::from("the guest returned a bad length"))?;
    let mut bytes = vec![0_u8; out_len_usize];
    memory
        .read(&store, out_ptr_usize, &mut bytes)
        .map_err(|error| format!("reading the guest output: {error}"))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use crate::sdk::WasmGuest;

    use super::call;

    const GUEST: &[u8] =
        include_bytes!("../../tests/fixtures/wasm_mill_guest/mill_into_exile.wasm");

    #[test]
    fn test_usage() {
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
        let bytes = call(&module, 1_000_000, &input, 1_000_000).unwrap();
        assert!(!bytes.is_empty(), "an outcomeless call still answers bytes");
        assert!(
            call(&module, 1_000_000, &input, 0).is_err(),
            "over the output limit"
        );
        assert!(call(&module, 10, &input, 1_000_000).is_err(), "out of fuel");
    }
}
