use crate::turns;

#[must_use]
pub const fn beginning_of(step: turns::Step) -> turns::BeginningOf {
    turns::BeginningOf(step)
}

#[cfg(test)]
mod tests {
    use crate::UPKEEP;
    use crate::YOU;
    use crate::abilities;
    use crate::rules;
    use crate::turns;

    #[test]
    fn test_usage() {
        let beginning = turns::beginning_of(UPKEEP);
        assert_eq!(*beginning, turns::Step::Upkeep);
        assert_eq!(
            beginning.of(YOU),
            abilities::TriggerEvent::BeginningOfStep(turns::Step::Upkeep, rules::Players::You)
        );
    }
}
