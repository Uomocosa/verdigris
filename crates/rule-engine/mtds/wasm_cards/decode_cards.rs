use magic_vocabulary::datalog::Symbols;
use magic_vocabulary::logic::{CardRequest, Cards};
use serde::Deserialize;

use crate::plugins;

pub fn decode_cards(wasm: &mut plugins::WasmCards, bytes: &[u8]) -> Result<Cards, String> {
    if bytes.len() > usize::try_from(plugins::MAX_PLUGIN_CARD_BYTES).unwrap_or(usize::MAX) {
        return Err(format!(
            "the plugin's cards are {} bytes, over the {} byte limit",
            bytes.len(),
            plugins::MAX_PLUGIN_CARD_BYTES
        ));
    }
    let (read, left) = Symbols::with_name_budget(wasm.name_budget_left, || {
        magic_vocabulary::terms::deserialize_entity::refusing_real_entities(|| {
            let mut deserializer = postcard::Deserializer::from_bytes(bytes);
            let cards = Cards::deserialize(plugins::DepthLimitedDeserializer::from_limits(
                &mut deserializer,
                plugins::MAX_DEPTH,
                plugins::MAX_CARD_ELEMENTS,
                plugins::MAX_CARD_HINT,
            ))
            .map_err(|error| {
                let reason = magic_vocabulary::terms::deserialize_entity::refusal_note()
                    .unwrap_or_else(|| error.to_string());
                format!("the plugin's cards are not cards: {reason}")
            })?;
            let rest = deserializer
                .finalize()
                .map_err(|error| format!("the plugin's cards are not cards: {error}"))?;
            if !rest.is_empty() {
                return Err(String::from("the plugin's cards have trailing bytes"));
            }
            Ok(cards)
        })
    });
    wasm.name_budget_left = left;
    let cards = read?;
    if cards.requests.len() > plugins::MAX_PLUGIN_CARDS {
        let first = cards.requests.first().map_or_else(String::new, |request| match request {
            CardRequest::Add(definition) | CardRequest::Replace(definition) => {
                definition.name.to_string()
            }
            CardRequest::Remove(name) => name.to_string(),
        });
        return Err(format!(
            "the plugin handed over {} requests, over the limit of {}; the first is '{first}'",
            cards.requests.len(),
            plugins::MAX_PLUGIN_CARDS
        ));
    }
    for (index, request) in cards.requests.iter().enumerate() {
        let definition = match request {
            CardRequest::Add(definition) | CardRequest::Replace(definition) => Some(definition),
            CardRequest::Remove(_) => None,
        };
        if let Some(definition) = definition
            && definition.name.is_empty()
        {
            return Err(format!("card number {index} from the plugin has no name"));
        }
    }
    Ok(cards)
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::{CardDefinition, CardRequest, Cards};

    use crate::plugins::WasmCards;
    use crate::testing::GRIZZLY_BEARS;

    use super::decode_cards;

    #[test]
    fn test_usage() {
        let bears = CardDefinition::from(GRIZZLY_BEARS);
        let mut handed = Cards::default();
        handed.add(bears);
        let bytes = postcard::to_allocvec(&handed).unwrap();
        let mut wasm = WasmCards::from_wasm(&[], 10, 0);
        let read = decode_cards(&mut wasm, &bytes).unwrap();
        assert_eq!(read.requests.len(), 1);
        let name = match &read.requests[0] {
            CardRequest::Add(definition) => definition.name.to_string(),
            other => panic!("expected an add, got {other:?}"),
        };
        assert_eq!(name, "Grizzly Bears");
        assert!(
            decode_cards(&mut wasm, &[0xFF]).is_err(),
            "garbage bytes are refused"
        );
    }
}
