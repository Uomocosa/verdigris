use crate::card_text;
use crate::logic;
use crate::terms;

pub fn controls(who: terms::ArgRef, filter: logic::Filter) -> logic::Condition {
    let controlled = logic::Filter::from_condition(card_text::points_to::<terms::Controller>(who));
    card_text::count(logic::Filter::permanent() & controlled & filter).is(terms::Value(1).or_more())
}

#[cfg(test)]
mod tests {
    use crate::SWAMP;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::controls;

    #[test]
    fn test_usage() {
        let defender = events::DeclareBlocker::BLOCKER.controller();
        let swamp = logic::Filter::card_type(terms::CardType::Land) & logic::Filter::subtype(SWAMP);
        assert_eq!(
            controls(defender, swamp.clone()),
            logic::Condition::CountOf(
                Box::new(
                    (*(logic::Filter::permanent()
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
