use crate::card_text;
use crate::logic;
use crate::terms;

pub fn control(who: terms::ArgRef, filter: logic::Filter) -> logic::Condition {
    let controlled = logic::Filter::from_condition(card_text::points_to::<terms::Controller>(who));
    card_text::count(card_text::permanent() & controlled & filter).is(terms::Value(1).or_more())
}

#[cfg(test)]
mod tests {
    use crate::SWAMP;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::control;

    #[test]
    fn test_usage() {
        let defender = events::DeclareBlocker::BLOCKER.controller();
        let swamp = card_text::card_type(terms::CardType::Land) & card_text::subtype(SWAMP);
        assert_eq!(
            control(defender, swamp.clone()),
            logic::Condition::CountOf(
                Box::new(
                    (*(card_text::permanent()
                        & logic::Filter::from_condition(
                            card_text::points_to::<terms::Controller>(defender)
                        )
                        & swamp))
                        .clone()
                ),
                terms::Value(1).or_more(),
            )
        );
    }
}
