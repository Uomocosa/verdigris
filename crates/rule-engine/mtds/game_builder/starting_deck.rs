use crate::cards;
use crate::testing;

pub fn starting_deck(setup: &testing::PlayerSetup) -> Vec<cards::CardDefinition> {
    setup
        .library
        .clone()
        .unwrap_or_else(|| vec![cards::CardDefinition::from(testing::GRIZZLY_BEARS); 12])
}

#[cfg(test)]
mod tests {
    use crate::testing::*;

    use super::starting_deck;

    #[test]
    fn test_usage() {
        let given = P1.library([GRIZZLY_BEARS]);
        assert_eq!(
            starting_deck(&given).len(),
            1,
            "103.2b: the starting deck is the library the setup was given"
        );
        assert_eq!(
            starting_deck(&P1).len(),
            12,
            "103.2b: a setup that names no library starts with the default library"
        );
    }
}
