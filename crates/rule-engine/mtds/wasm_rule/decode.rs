use magic_vocabulary::datalog::Symbols;
use serde::Deserialize;

use crate::plugins;

pub fn decode(
    wasm: &mut plugins::WasmRule,
    bytes: &[u8],
) -> Result<plugins::CarriedOutcome, String> {
    let (read, left) = Symbols::with_name_budget(wasm.name_budget_left, || {
        let mut deserializer = postcard::Deserializer::from_bytes(bytes);
        let reply = verdigris_plugin::Reply::deserialize(plugins::DepthLimitedDeserializer::new(
            &mut deserializer,
        ))
        .map_err(|error| format!("the guest output is not a reply: {error}"))?;
        let questions = reply.questions;
        let outcome = reply.outcome;
        let rest = deserializer
            .finalize()
            .map_err(|error| format!("the guest output is not an outcome: {error}"))?;
        if !rest.is_empty() {
            return Err(String::from("the guest output has trailing bytes"));
        }
        Ok((outcome, questions))
    });
    wasm.name_budget_left = left;
    let (outcome, guest_questions) = read?;
    wasm.validate(&outcome)?;
    let outcome = wasm.translate_outcome(&outcome)?;
    let questions = wasm.translate_questions(guest_questions)?;
    Ok((outcome, questions))
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use magic_vocabulary::logic::Outcome;
    use magic_vocabulary::prelude::{EXILE, LIBRARY, put, top};
    use magic_vocabulary::terms;

    use crate::players;
    use crate::plugins::WasmRule;

    use super::decode;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(9));
        let mut wasm = WasmRule::from_wasm(&[], 10, 0);
        let handle = wasm.handle_for(player);
        let guest_player = magic_vocabulary::terms::PlayerId(Entity::from_bits(u64::from(handle)));
        let outcome = put(top(5).of(LIBRARY.of(guest_player))).into(EXILE.of(guest_player));
        let bytes = postcard::to_allocvec(&verdigris_plugin::Reply {
            outcome,
            questions: Vec::new(),
        })
        .unwrap();
        let (decoded, _questions) = decode(&mut wasm, &bytes).unwrap();
        assert_eq!(decoded.actions.len(), 1);
        assert_eq!(
            decoded,
            put(top(5).of(LIBRARY.of(player))).into(EXILE.of(player))
        );
        let unknowns = [
            Outcome {
                actions: vec![magic_vocabulary::logic::Action::Event {
                    event: magic_vocabulary::logic::EventById {
                        id: terms::EventId("999.9/bogus"),
                        args: Vec::new(),
                    },
                }],
            },
            Outcome {
                actions: vec![magic_vocabulary::logic::Action::ChangeNumber {
                    subject: Entity::from_bits(u64::from(handle)),
                    number: terms::ComponentId("999/bogus"),
                    delta: 1,
                }],
            },
            Outcome {
                actions: vec![magic_vocabulary::logic::Action::Becomes {
                    subject: Entity::from_bits(u64::from(handle)),
                    state: terms::ComponentId("999/bogus"),
                    held: true,
                }],
            },
        ];
        for unknown in unknowns {
            let bytes = postcard::to_allocvec(&verdigris_plugin::Reply {
                outcome: unknown,
                questions: Vec::new(),
            })
            .unwrap();
            assert!(
                decode(&mut wasm, &bytes).is_err(),
                "unknown guest ids are refused"
            );
        }
        assert!(
            decode(&mut wasm, &[0x80]).is_err(),
            "truncated bytes are refused"
        );
        let mut trailing = bytes;
        trailing.push(0);
        assert!(
            decode(&mut wasm, &trailing).is_err(),
            "trailing bytes are refused"
        );
        let named_zone = magic_vocabulary::terms::Zone::Owned {
            name: magic_vocabulary::terms::OwnedZoneName::new(
                magic_vocabulary::terms::ZoneName::Library,
            ),
            of: magic_vocabulary::terms::Subject::One(magic_vocabulary::terms::ArgRef::Arg(
                magic_vocabulary::terms::ArgId("cardbytes-budget-test/guest-name"),
            )),
        };
        let named = put(top(1).of(named_zone)).into(EXILE.of(guest_player));
        let named_bytes = postcard::to_allocvec(&verdigris_plugin::Reply {
            outcome: named,
            questions: Vec::new(),
        })
        .unwrap();
        wasm.name_budget_left = 0;
        assert!(
            decode(&mut wasm, &named_bytes).is_err(),
            "a new name over the guest's budget is refused"
        );
        assert_eq!(wasm.name_budget_left, 0);
        wasm.name_budget_left = 1;
        assert!(decode(&mut wasm, &named_bytes).is_ok());
        assert_eq!(wasm.name_budget_left, 0, "the new name spent the budget");
        assert!(
            decode(&mut wasm, &named_bytes).is_ok(),
            "the same name again is already known, so it is free"
        );
    }
}
