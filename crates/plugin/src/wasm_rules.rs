#[macro_export]
macro_rules! wasm_rules {
    (game: $game:ty; $($name:literal => $rule:path),+ $(,)?) => {
        struct Plugin;

        $crate::wit::export!(Plugin);

        impl $crate::wit::Guest for Plugin {
            fn answer(rule: String, call: Vec<u8>) -> Result<Vec<u8>, String> {
                match rule.as_str() {
                    $(
                        $name => {
                            let call: $crate::Call<$game> = postcard::from_bytes(&call)
                                .map_err(|error| format!("{}: cannot decode the call: {error}", $name))?;
                            let reply = $crate::traits::wasm_rule::WasmRule::answer($rule, call);
                            postcard::to_allocvec(&reply)
                                .map_err(|error| format!("{}: cannot encode the reply: {error}", $name))
                        }
                    )*
                    other => Err(format!("unknown rule: {other}")),
                }
            }
        }
    };
}

// no test_usage necessary
