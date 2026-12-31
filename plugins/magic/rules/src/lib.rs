#![cfg_attr(test, allow(clippy::panic_in_result_fn))]

extern crate self as magic_rules;

#[path = "../__comprehensive_rules__/mod.rs"]
pub mod comprehensive_rules;

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use magic_vocabulary::terms;

    use super::comprehensive_rules::r701_17a_mill::r701_17a_mill;

    #[test]
    fn test_usage() {
        let mill = magic_vocabulary::events::Mill {
            player: terms::PlayerId(Entity::from_bits(1)),
            amount: 2,
            cause: terms::EventId("test/mill"),
        };
        assert_eq!(r701_17a_mill(mill).actions.len(), 1);
    }
}
