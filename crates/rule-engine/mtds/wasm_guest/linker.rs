use crate::plugins;

pub fn linker<'w, 's, 'guest>(
    engine: &wasmi::Engine,
) -> Result<wasmi::Linker<plugins::HostData<'w, 's, 'guest>>, String> {
    let mut linker = wasmi::Linker::new(engine);
    let words = [
        wasmi::ValType::I32,
        wasmi::ValType::I32,
        wasmi::ValType::I32,
    ];
    linker
        .func_new(
            "$root",
            "read",
            wasmi::FuncType::new(words, []),
            |mut caller: wasmi::Caller<'_, plugins::HostData<'_, '_, '_>>,
             params: &[wasmi::Val],
             _results: &mut [wasmi::Val]| {
                plugins::WasmGuest::read_guest(&mut caller, params)
            },
        )
        .map_err(|error| format!("defining the guest read: {error}"))?;
    Ok(linker)
}

#[cfg(test)]
mod tests {
    use super::linker;

    #[test]
    fn test_usage() {
        let engine = wasmi::Engine::default();
        assert!(linker(&engine).is_ok());
    }
}
