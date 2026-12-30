use crate::logic;
use crate::terms;

pub fn no_maximum_hand_size(all: &logic::ObjectsGroup) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::value::<terms::MaximumHandSize>(),
            change: terms::Change::NoMaximum,
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::terms;

    use crate::logic;

    use crate::card_text;

    #[test]
    fn test_usage() {
        let ability = card_text::all(PLAYER).no_maximum_hand_size();
        assert_eq!(ability.filter, logic::Filter::from(PLAYER));
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::value::<terms::MaximumHandSize>(),
                change: terms::Change::NoMaximum,
            })
        );
    }
}
