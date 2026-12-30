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
        let input =
            postcard::to_allocvec(&(0_u32, Vec::<magic_vocabulary::events::Mill>::new())).unwrap();
        let bytes = WasmGuest::call(&module, 1_000_000, &input, 1_000_000).unwrap();
        assert!(!bytes.is_empty(), "an outcomeless call still answers bytes");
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
