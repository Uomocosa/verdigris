use verdigris_rule_engine::cards::{CardDefinition, Color, ManaSymbol};

use crate::{MagicMatch, MatchError};

pub fn commander_deck(
    name: &str,
    seed: u64,
    seat: usize,
) -> Result<(CardDefinition, Vec<CardDefinition>), MatchError> {
    let commander_card = verdigris_rule_engine::testing::ALL_CARDS
        .iter()
        .find(|candidate| *candidate.name == name)
        .ok_or(MatchError::UnknownDeck)?;
    let commander = CardDefinition::from(*commander_card);
    if !commander.type_line.supertypes.contains(&verdigris_rule_engine::cards::Supertype::Legendary)
        || !commander.type_line.types.contains(&verdigris_rule_engine::cards::CardType::Creature)
    {
        return Err(MatchError::UnknownDeck);
    }
    let identity = MagicMatch::color_identity(&commander);
    let mut pool = MagicMatch::commander_pool(&identity, name);
    pool.sort_by(|left, right| {
        let value = |definition: &CardDefinition| {
            definition
                .cost
                .printed_symbols()
                .iter()
                .map(|symbol| match symbol {
                    ManaSymbol::Generic(amount) => *amount,
                    _ => 1,
                })
                .sum::<u32>()
        };
        value(left).cmp(&value(right)).then_with(|| left.name.cmp(&right.name))
    });
    pool.truncate(61);
    let basic_for = |color: Color| -> &'static str {
        match color {
            Color::White => "Plains",
            Color::Blue => "Island",
            Color::Black => "Swamp",
            Color::Red => "Mountain",
            Color::Green => "Forest",
        }
    };
    let basic_colors: Vec<Color> =
        identity.iter().copied().filter(|color| *color != Color::White).collect();
    let mut basics: Vec<CardDefinition> = Vec::new();
    if !basic_colors.is_empty() {
        for index in 0..38_u32 {
            let color = basic_colors
                .get(
                    usize::try_from(
                        index.rem_euclid(u32::try_from(basic_colors.len()).unwrap_or(1)),
                    )
                    .unwrap_or(0),
                )
                .copied()
                .unwrap_or(Color::Green);
            let land_name = basic_for(color);
            let land = verdigris_rule_engine::testing::ALL_CARDS
                .iter()
                .find(|candidate| *candidate.name == land_name)
                .ok_or(MatchError::UnknownCard)?;
            basics.push(CardDefinition::from(*land));
        }
    }
    let mut library: Vec<CardDefinition> = pool.into_iter().chain(basics).collect();
    let mut state = seed
        .wrapping_add(0x2545_F491_4F6C_DD1D)
        .wrapping_add(u64::try_from(seat).unwrap_or(0).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    for index in (1..library.len()).rev() {
        let bound = u64::try_from(index.saturating_add(1)).unwrap_or(1);
        let other =
            usize::try_from(MagicMatch::next_random(&mut state).rem_euclid(bound)).unwrap_or(0);
        library.swap(index, other);
    }
    Ok((commander, library))
}

#[cfg(test)]
mod tests {
    use crate::MagicMatch;

    use super::commander_deck;

    #[test]
    fn test_usage() {
        let names = MagicMatch::commander_names();
        let (commander, library) = commander_deck(&names[0], 7, 0).expect("a commander deck");
        assert_eq!(
            library.len() + 1,
            100,
            "ninety-nine in the library and the commander"
        );
        assert_eq!(commander.name.as_str(), names[0]);
    }

    #[test]
    fn commander_decks_are_singletons_in_their_commanders_colours() {
        use std::collections::BTreeSet;

        for name in MagicMatch::commander_names() {
            let (commander, library) = commander_deck(&name, 7, 0).expect("a commander deck");
            assert_eq!(
                library.len() + 1,
                100,
                "{name}: exactly 100 cards including the commander"
            );
            let identity = MagicMatch::color_identity(&commander);
            let commander_name = commander.name.to_string();
            let mut seen: BTreeSet<String> = BTreeSet::new();
            seen.insert(commander_name);
            for definition in &library {
                let card_identity = MagicMatch::color_identity(definition);
                assert!(
                    card_identity.iter().all(|color| identity.contains(color)),
                    "{name}: {} is outside its colours",
                    definition.name.as_str()
                );
                let is_basic = definition
                    .type_line
                    .supertypes
                    .contains(&verdigris_rule_engine::cards::Supertype::Basic);
                if !is_basic {
                    assert!(
                        seen.insert(definition.name.to_string()),
                        "{name}: {} appears twice",
                        definition.name.as_str()
                    );
                }
            }
        }
    }
}
