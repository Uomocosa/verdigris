#[macro_export]
macro_rules! wasm_rules {
    (game: $game:ty; $($name:literal => $rule:path),+ $(,)?) => {
        struct Plugin;

        struct GuestReads;

        impl GuestReads {
            fn ask(
                question: &magic_engine::GameQuestion,
            ) -> Result<magic_engine::GameAnswer, $crate::ReadError> {
                let bytes = postcard::to_allocvec(question)
                    .map_err(|error| $crate::ReadError::Failed(error.to_string()))?;
                let answer = $crate::wit::read(&bytes)
                    .map_err($crate::ReadError::Failed)?;
                postcard::from_bytes(&answer)
                    .map_err(|error| $crate::ReadError::Failed(error.to_string()))
            }
        }

        impl magic_engine::traits::engine_reads::EngineReads for GuestReads {
            fn read_players(
                &self,
            ) -> Result<Vec<magic_engine::PlayerSnapshot>, $crate::ReadError> {
                match Self::ask(&magic_engine::GameQuestion::Players)? {
                    magic_engine::GameAnswer::Players(players) => Ok(players),
                    other => Err($crate::ReadError::Failed(format!(
                        "the host answered the wrong question: {other:?}"
                    ))),
                }
            }

            fn read_all(
                &self,
                filter: &magic_engine::Filter,
            ) -> Result<Vec<magic_engine::ObjectSnapshot>, $crate::ReadError> {
                match Self::ask(&magic_engine::GameQuestion::All(filter.clone()))? {
                    magic_engine::GameAnswer::All(objects) => Ok(objects),
                    other => Err($crate::ReadError::Failed(format!(
                        "the host answered the wrong question: {other:?}"
                    ))),
                }
            }

            fn read_active_player(
                &self,
            ) -> Result<Option<u32>, $crate::ReadError> {
                match Self::ask(&magic_engine::GameQuestion::ActivePlayer)? {
                    magic_engine::GameAnswer::ActivePlayer(active) => Ok(active),
                    other => Err($crate::ReadError::Failed(format!(
                        "the host answered the wrong question: {other:?}"
                    ))),
                }
            }
        }

        $crate::wit::export!(Plugin);

        impl $crate::wit::Guest for Plugin {
            fn answer(rule: String, call: Vec<u8>) -> Result<Vec<u8>, String> {
                match rule.as_str() {
                    $(
                        $name => {
                            let call: $crate::Call<$game> = postcard::from_bytes(&call)
                                .map_err(|error| format!("{}: cannot decode the call: {error}", $name))?;
                            let reads = GuestReads;
                            let game = call.game.borrowed(&reads);
                            let call = $crate::Call {
                                events: call.events,
                                game,
                            };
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
