use magic_vocabulary::datalog::Symbols;
use magic_vocabulary::logic::{Action, ArgValue, Outcome, PutObjects};
use magic_vocabulary::terms;
use serde::Deserialize;

use crate::sdk;

pub fn decode(wasm: &mut sdk::WasmMill, bytes: &[u8]) -> Result<Outcome, String> {
    let (read, left) = Symbols::with_name_budget(wasm.name_budget_left, || {
        let mut deserializer = postcard::Deserializer::from_bytes(bytes);
        let outcome = Outcome::deserialize(sdk::DepthLimitedDeserializer::new(&mut deserializer))
            .map_err(|error| format!("the guest output is not an outcome: {error}"))?;
        let rest = deserializer
            .finalize()
            .map_err(|error| format!("the guest output is not an outcome: {error}"))?;
        if !rest.is_empty() {
            return Err(String::from("the guest output has trailing bytes"));
        }
        Ok(outcome)
    });
    wasm.name_budget_left = left;
    let outcome = read?;
    let mut actions = Vec::new();
    for action in outcome.actions {
        actions.push(match action {
            Action::Put { objects, zone } => Action::Put {
                objects: match objects {
                    PutObjects::Cards(_) => {
                        return Err(String::from(
                            "the guest named specific cards, which it was never handed",
                        ));
                    }
                    PutObjects::TopOf { zone, count } => PutObjects::TopOf {
                        zone: wasm.translate_zone(zone)?,
                        count,
                    },
                },
                zone: wasm.translate_zone(zone)?,
            },
            Action::Event { event } => {
                let mut args = Vec::new();
                for (id, value) in event.args {
                    let value = match value {
                        ArgValue::Player(player) => {
                            ArgValue::Player(wasm.translate_player(player)?)
                        }
                        ArgValue::Entity(entity) => {
                            ArgValue::Entity(*wasm.translate_player(terms::PlayerId(entity))?)
                        }
                        other => other,
                    };
                    args.push((id, value));
                }
                Action::Event {
                    event: magic_vocabulary::logic::EventById { id: event.id, args },
                }
            }
            Action::ChangeNumber {
                subject,
                number,
                delta,
            } => Action::ChangeNumber {
                subject: *wasm.translate_player(terms::PlayerId(subject))?,
                number,
                delta,
            },
            Action::Becomes {
                subject,
                state,
                held,
            } => Action::Becomes {
                subject: *wasm.translate_player(terms::PlayerId(subject))?,
                state,
                held,
            },
        });
    }
    Ok(Outcome { actions })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use magic_vocabulary::prelude::{EXILE, LIBRARY, put, top};

    use crate::players;
    use crate::sdk::WasmMill;

    use super::decode;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(9));
        let mut wasm = WasmMill::from_wasm(&[], 10, 0);
        let handle = wasm.handle_for(player);
        let guest_player = magic_vocabulary::terms::PlayerId(Entity::from_bits(u64::from(handle)));
        let outcome = put(top(5).of(LIBRARY.of(guest_player))).into(EXILE.of(guest_player));
        let bytes = postcard::to_allocvec(&outcome).unwrap();
        let decoded = decode(&mut wasm, &bytes).unwrap();
        assert_eq!(decoded.actions.len(), 1);
        assert_eq!(
            decoded,
            put(top(5).of(LIBRARY.of(player))).into(EXILE.of(player))
        );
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
        let named_bytes = postcard::to_allocvec(&named).unwrap();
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
