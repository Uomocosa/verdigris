use serde::Deserialize;
use std::collections::HashSet;
use vocabulary::datalog::Symbols;
use vocabulary::logic::CardDefinition;

use crate::sdk;

pub fn decode_cards(
    wasm: &mut sdk::WasmCards,
    bytes: &[u8],
) -> Result<Vec<CardDefinition>, String> {
    if bytes.len() > usize::try_from(sdk::MAX_PLUGIN_CARD_BYTES).unwrap_or(usize::MAX) {
        return Err(format!(
            "the plugin's cards are {} bytes, over the {} byte limit",
            bytes.len(),
            sdk::MAX_PLUGIN_CARD_BYTES
        ));
    }
    let (read, left) = Symbols::with_name_budget(wasm.name_budget_left, || {
        vocabulary::terms::deserialize_entity::refusing_real_entities(|| {
            let mut deserializer = postcard::Deserializer::from_bytes(bytes);
            let cards =
                Vec::<CardDefinition>::deserialize(sdk::DepthLimitedDeserializer::from_limits(
                    &mut deserializer,
                    sdk::MAX_DEPTH,
                    sdk::MAX_CARD_ELEMENTS,
                    sdk::MAX_CARD_HINT,
                ))
                .map_err(|error| {
                    let reason = vocabulary::terms::deserialize_entity::refusal_note()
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
    if cards.len() > sdk::MAX_PLUGIN_CARDS {
        let first =
            cards.first().map_or_else(|| String::from("<none>"), |card| card.name.to_string());
        return Err(format!(
            "the plugin handed over {} cards, over the limit of {}; the first is '{first}'",
            cards.len(),
            sdk::MAX_PLUGIN_CARDS
        ));
    }
    let mut seen: HashSet<String> = HashSet::new();
    for (index, card) in cards.iter().enumerate() {
        if card.name.is_empty() {
            return Err(format!("card number {index} from the plugin has no name"));
        }
        if !seen.insert(card.name.to_string()) {
            return Err(format!(
                "the plugin handed over '{}' twice; a plugin's cards must have distinct names",
                *card.name
            ));
        }
    }
    Ok(cards)
}

#[cfg(test)]
mod tests {
    use vocabulary::logic::CardDefinition;

    use crate::sdk::WasmCards;
    use crate::testing::GRIZZLY_BEARS;

    use super::decode_cards;

    #[test]
    fn test_usage() {
        let bears = CardDefinition::from(GRIZZLY_BEARS);
        let bytes = postcard::to_allocvec(&vec![bears]).unwrap();
        let mut wasm = WasmCards::from_wasm(&[], 10, 0);
        let cards = decode_cards(&mut wasm, &bytes).unwrap();
        assert_eq!(cards.len(), 1);
        assert_eq!(
            cards.first().map(|card| card.name.to_string()),
            Some(String::from("Grizzly Bears"))
        );
        assert!(
            decode_cards(&mut wasm, &[0xFF]).is_err(),
            "garbage bytes are refused"
        );
    }
}
