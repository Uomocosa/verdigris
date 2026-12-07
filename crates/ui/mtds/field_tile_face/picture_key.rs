use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::cards;

pub fn picture_key(face: &cards::FieldTileFace) -> u64 {
    let mut hasher = DefaultHasher::new();
    face.name.hash(&mut hasher);
    face.tint.hash(&mut hasher);
    face.power_toughness.hash(&mut hasher);
    face.power_toughness_color.hash(&mut hasher);
    face.art_path.hash(&mut hasher);
    for counter in &face.counter_labels {
        counter.label.hash(&mut hasher);
        counter.amount.hash(&mut hasher);
    }
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::testing::PreviewCard;

    use super::picture_key;

    #[test]
    fn test_usage() {
        let plain =
            cards::FieldTileFace::from(&PreviewCard::new((GRIZZLY_BEARS.definition)()).build());
        let buffed = cards::FieldTileFace::from(
            &PreviewCard::new((GRIZZLY_BEARS.definition)())
                .with_counter(PLUS_ONE_PLUS_ONE, 2)
                .with_current_power_toughness(4, 4)
                .build(),
        );
        assert_eq!(picture_key(&plain), picture_key(&plain));
        assert_ne!(picture_key(&plain), picture_key(&buffed));
    }
}
