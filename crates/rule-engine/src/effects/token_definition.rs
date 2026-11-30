pub use vocabulary::effects::TokenDefinition;

#[cfg(test)]
mod tests {
    use crate::testing;

    use super::TokenDefinition;

    #[test]
    fn test_usage() {
        let token = TokenDefinition::from(testing::SOLDIER_TOKEN.definition);

        assert_eq!(*token.definition().name, "Soldier");
        assert_eq!(
            token,
            TokenDefinition::from(testing::SOLDIER_TOKEN.definition)
        );
    }
}
