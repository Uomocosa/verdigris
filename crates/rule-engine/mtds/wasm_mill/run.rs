use bevy::prelude::Entity;
use vocabulary::events::Mill;
use vocabulary::logic::Outcome;
use vocabulary::logic::event::Event;
use vocabulary::terms::PlayerId;

use crate::players;
use crate::sdk;

const MAX_OUTPUT: u32 = 1_000_000;
const MAX_MEMORY: usize = 16 * 1024 * 1024;

pub fn run(
    wasm: &mut sdk::WasmMill,
    mills: &[(players::PlayerId, u32)],
) -> Result<Outcome, String> {
    let Some(module) = &wasm.module else {
        return Err(wasm
            .errors
            .first()
            .cloned()
            .unwrap_or_else(|| String::from("701.17a wasm rule: no module loaded")));
    };
    let engine = module.engine().clone();
    let limits =
        wasmi::StoreLimitsBuilder::new().memory_size(MAX_MEMORY).trap_on_grow_failure(true).build();
    let mut store = wasmi::Store::new(&engine, limits);
    store.limiter(|limits| limits);
    store.set_fuel(wasm.fuel).map_err(|error| format!("setting fuel: {error}"))?;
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

    let handed: Vec<Mill> = mills
        .iter()
        .map(|(player, amount)| Mill {
            player: PlayerId(Entity::from_bits(u64::from(wasm.handle_for(*player)))),
            amount: *amount,
            cause: Mill::ID,
        })
        .collect();
    let input = postcard::to_allocvec(&(wasm.switch, handed))
        .map_err(|error| format!("encoding the guest input: {error}"))?;
    let input_len = u32::try_from(input.len()).map_err(|_| String::from("input too large"))?;
    let ptr = alloc
        .call(&mut store, input_len.max(1))
        .map_err(|error| format!("allocating guest input: {error}"))?;
    let ptr_usize =
        usize::try_from(ptr).map_err(|_| String::from("the guest returned a bad pointer"))?;
    memory
        .write(&mut store, ptr_usize, &input)
        .map_err(|error| format!("writing the guest input: {error}"))?;
    let packed = guest_run
        .call(&mut store, (ptr, input_len))
        .map_err(|error| format!("the guest trapped: {error}"))?;
    let out_ptr = u32::try_from(packed & 0xffff_ffff)
        .map_err(|_| String::from("the guest returned a bad pointer"))?;
    let out_len =
        u32::try_from(packed >> 32).map_err(|_| String::from("the guest returned a bad length"))?;
    if out_len > MAX_OUTPUT {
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
    wasm.decode(&bytes)
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::WasmMill;

    use super::run;

    const GUEST: &[u8] =
        include_bytes!("../../tests/fixtures/wasm_mill_guest/mill_into_exile.wasm");

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(3));
        let mut wasm = WasmMill::from_wasm(GUEST, 1_000_000, 0);
        let outcome = run(&mut wasm, &[(player, 2)]).unwrap();
        assert_eq!(outcome.actions.len(), 1);
        let mut looping = WasmMill::from_wasm(GUEST, 10_000, 1);
        assert!(run(&mut looping, &[(player, 2)]).is_err());
    }
}
